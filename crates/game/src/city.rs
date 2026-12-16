//! The city map between missions (ADR 0015).
//!
//! `sim::city::Campaign` holds the rules; this module shows the campaign as a full-screen
//! panel and turns keys into campaign commands:
//!
//! - On the city map, 1 to 9 answer the incident in that district, and Space waits a day.
//! - In a mission, once the results are up, Enter debriefs it and returns to the city.
//!
//! While the city map is up, `BattlePaused` keeps the battle from taking input.

use bevy::prelude::*;
use sim::city::{Campaign, CityError, CityEvent, MissionPlan};
use sim::heat::{EXPOSE_AT, INQUIRY_AT};
use sim::results::Stance;
use sim::scrutiny::PRESS_ARRIVES;

use crate::battle_view::{BattlePaused, BattleSim};
use crate::fog::FogMemory;
use crate::results::{FactionNames, Mission, MissionResults};

/// The campaign, what happened last, and whether the city map is up.
#[derive(Resource, Clone, Debug)]
pub struct CityLayer {
    pub campaign: Campaign,
    /// What the last command reported, oldest first.
    pub news: Vec<CityEvent>,
    /// Why the last command was refused, if it was.
    pub refusal: Option<CityError>,
    /// `Some` while a mission is being fought; the city map is up otherwise.
    pub mission: Option<MissionPlan>,
}

impl CityLayer {
    pub fn new(campaign: Campaign, news: Vec<CityEvent>) -> Self {
        Self {
            campaign,
            news,
            refusal: None,
            mission: None,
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

/// The city map: a campaign between missions, shown over the battle.
pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<CityLayer>() {
            app.insert_resource(CityLayer::prototype());
        }
        app.init_resource::<FactionNames>()
            .init_resource::<Mission>()
            .init_resource::<MissionResults>()
            .insert_resource(BattlePaused)
            .add_systems(Update, (city_keys, show_city).chain());
    }
}

/// Number keys for districts, in roster order.
const DISTRICT_KEYS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

/// Turn keys into campaign commands: launch, wait, or debrief.
#[allow(clippy::too_many_arguments)]
pub fn city_keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    sim: Option<ResMut<BattleSim>>,
    mut mission: ResMut<Mission>,
    mut results: ResMut<MissionResults>,
    fog: Option<ResMut<FogMemory>>,
) {
    if city.mission.is_some() {
        if keys.just_pressed(KeyCode::Enter)
            && let Some(report) = results.0.clone()
        {
            let outcome = city.campaign.debrief(&report);
            city.record(outcome);
            city.mission = None;
            results.0 = None;
            commands.insert_resource(BattlePaused);
        }
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        let outcome = city.campaign.wait();
        city.record(outcome);
        return;
    }
    let pressed = DISTRICT_KEYS.iter().position(|k| keys.just_pressed(*k));
    let Some(district) = pressed.and_then(|i| city.campaign.districts().get(i).map(|d| d.id))
    else {
        return;
    };
    match city.campaign.launch(district) {
        Ok(plan) => {
            city.refusal = None;
            city.news.clear();
            city.mission = Some(plan);
            if let Some(mut sim) = sim {
                sim.launch(plan);
            }
            if let Some(mut fog) = fog {
                *fog = FogMemory::default();
            }
            mission.0 = plan.context;
            results.0 = None;
            commands.remove_resource::<BattlePaused>();
        }
        Err(e) => city.refusal = Some(e),
    }
}

impl CityLayer {
    fn record(&mut self, outcome: Result<Vec<CityEvent>, CityError>) {
        match outcome {
            Ok(events) => {
                self.news = events;
                self.refusal = None;
            }
            Err(e) => self.refusal = Some(e),
        }
    }
}

/// Rebuild the city panel (or, in a mission with results up, the debrief hint)
/// whenever the city or the results change.
pub fn show_city(
    mut commands: Commands,
    city: Res<CityLayer>,
    results: Res<MissionResults>,
    names: Res<FactionNames>,
    panels: Query<Entity, With<CityPanel>>,
    assets: Option<Res<AssetServer>>,
) {
    if !city.is_changed() && !results.is_changed() && !names.is_changed() {
        return;
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let text = TextFont {
        font_size: FontSize::Px(18.0),
        ..default()
    };
    let colour = TextColor(Color::srgb(0.92, 0.94, 0.9));
    if city.mission.is_some() {
        if results.0.is_some() {
            commands.spawn((
                CityPanel,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0),
                    bottom: Val::Px(24.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.07, 0.1, 0.85)),
                children![(
                    Text::new("Enter: debrief and return to the city"),
                    text,
                    colour
                )],
            ));
        }
        return;
    }
    let mut panel = commands.spawn((
        CityPanel,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::all(Val::Px(32.0)),
            overflow: Overflow::clip(),
            ..default()
        },
        GlobalZIndex(10),
        BackgroundColor(Color::srgb(0.05, 0.07, 0.1)),
    ));
    if let Some(assets) = assets {
        panel.with_child((
            ImageNode::new(assets.load("city/calyx-eve.png")),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Vw(100.0),
                height: Val::Vh(100.0),
                min_width: Val::Vh(100.0 * 16.0 / 9.0),
                min_height: Val::Vw(100.0 * 9.0 / 16.0),
                ..default()
            },
        ));
    }
    panel.with_child((
        Node {
            width: Val::Percent(100.0),
            max_width: Val::Px(770.0),
            align_self: AlignSelf::FlexStart,
            padding: UiRect::all(Val::Px(24.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.07, 0.1, 0.91)),
        children![(
            Text::new(city_lines(&city, &names).join("\n")),
            text,
            colour
        )],
    ));
}

/// The lines of the city map, top to bottom.
pub fn city_lines(city: &CityLayer, names: &FactionNames) -> Vec<String> {
    let c = &city.campaign;
    let mut lines = vec![
        format!("CALYX, day {}", c.day()),
        String::new(),
        format!("Funding: {}", c.funding()),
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
        } else if let Some(incident) = c.incident(d.id) {
            format!(
                "INCIDENT ({}), {} left",
                match incident.stance {
                    Stance::Requested => "they asked for us",
                    Stance::Uninvited => "uninvited",
                },
                days_text(incident.days_left)
            )
        } else {
            "quiet".to_string()
        };
        lines.push(format!(
            "  {}  {} ({}): heat {}, {}",
            i + 1,
            d.name,
            names.name(d.owner),
            c.heat(d.id),
            state
        ));
    }
    lines.push(String::new());
    lines.push(format!(
        "Heat fades 1 a day. From {PRESS_ARRIVES} the press is there from the start, and a warm district gets it sooner; at {EXPOSE_AT} Panorama runs an exposé (funding cut); at {INQUIRY_AT} Pax Mutual shuts the agency out of the district."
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

/// One event, as a line of news.
pub fn event_line(e: &CityEvent, c: &Campaign, names: &FactionNames) -> String {
    let district = |id| c.district(id).map_or("Unknown district", |d| d.name);
    match *e {
        CityEvent::IncidentOpened {
            district: d,
            stance,
        } => format!(
            "New incident in {}{}",
            district(d),
            match stance {
                Stance::Requested => ", at the owner's request",
                Stance::Uninvited => "",
            }
        ),
        CityEvent::IncidentIgnored {
            district: d,
            owner,
            standing,
        } => format!(
            "{} dealt with the incident in {} without us: standing {}",
            names.name(owner),
            district(d),
            signed(standing)
        ),
        CityEvent::MissionDebriefed {
            district: d,
            heat_added,
            cover_up_paid,
            faction,
            standing,
        } => format!(
            "Mission in {}: heat +{}, cover-up cost {}, standing with {} {}",
            district(d),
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
        CityEvent::GrantPaid { amount } => format!("Senate grant: +{amount}"),
    }
}

/// Why the campaign refused a command, in a few words.
pub fn explain(e: CityError) -> &'static str {
    match e {
        CityError::UnknownDistrict => "no such district",
        CityError::NoIncident => "nothing to answer there",
        CityError::DistrictClosed => "a Pax Mutual inquiry keeps us out",
        CityError::MissionUnderway => "a mission is under way",
        CityError::NoMission => "no mission to debrief",
        CityError::MissionUnfinished => "the mission has not ended",
    }
}

fn days_text(days: u32) -> String {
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
        assert_eq!(lines[0], "CALYX, day 1");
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
}
