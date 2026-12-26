//! The results screen (AGENTS.md, "Current milestone", item 5).
//!
//! `sim::results` computes the report; this module presents it
//! on screen. When the battle in `BattleSim` is decided, `publish_results` sets
//! `MissionResults` to `Some(report)` and the panel appears; setting it back to `None`
//! removes it.

mod team;
pub(crate) use team::ReportBody;

use std::collections::BTreeMap;

use bevy::prelude::*;
use sim::battle::Outcome;
use sim::grid::FactionId;
use sim::results::{Assistance, MissionContext, MissionReport, Stance, mission_report};
use sim::scrutiny::Band;

use crate::battle_view::{BattlePaused, BattleSim, UnitAssets};
use crate::models::motion::CombatPlayback;
use crate::symbols::{Mark, Symbol, Symbols};

/// The report to show, if the mission has ended.
#[derive(Resource, Clone, Debug, Default)]
pub struct MissionResults(pub Option<MissionReport>);

/// Standalone prototype battles enter the market uninvited.
pub(crate) const PROTOTYPE_CONTEXT: MissionContext = MissionContext {
    district_owner: sim::prototype_map::DISTRICT_OWNER,
    stance: Stance::Uninvited,
};

/// Display names for factions. Placeholder until the faction roster moves into data
/// files (AGENTS.md, "Data over hard-coding"); unnamed factions show as "Faction N".
#[derive(Resource, Clone, Debug, Default)]
pub struct FactionNames(pub BTreeMap<FactionId, String>);

impl FactionNames {
    pub fn name(&self, id: FactionId) -> String {
        self.0
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("Faction {}", id.0))
    }
}

/// The prototype's factions (`sim::prototype_map`). Placeholders until the roster lives
/// in data files; the market ward's owner is not named yet.
pub fn prototype_faction_names() -> FactionNames {
    use sim::prototype_map::{BIOTECH_HOUSE, DISTRICT_OWNER, POWER_UTILITY, WATER_MONOPOLY};
    use sim::sites::*;
    FactionNames(BTreeMap::from([
        (SENATE, Building::Senate.name()),
        (RESERVE, "Founders' Reserve".into()),
        (PAX, "Pax Mutual".into()),
        (PANORAMA, "Panorama".into()),
        (SKYWARD, "Skyward".into()),
        (CAISSON, "Caisson Syndicate".into()),
        (DISTRICT_OWNER, "Market owner (unnamed)".to_string()),
        (BIOTECH_HOUSE, "House Amarant".to_string()),
        (WATER_MONOPOLY, "Watershed Conservancy".to_string()),
        (POWER_UTILITY, "Wellspring Authority".to_string()),
    ]))
}

/// Marks the results panel so it can be replaced or removed.
#[derive(Component, Clone, Copy, Debug)]
pub struct ResultsPanel;

/// Shows `MissionResults` as an overlay panel.
pub struct ResultsPlugin;

impl Plugin for ResultsPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<crate::keycap::KeycapPlugin>() {
            app.add_plugins(crate::keycap::KeycapPlugin);
        }
        app.init_resource::<MissionResults>()
            .init_resource::<FactionNames>()
            .init_resource::<crate::portraits::Portraits>()
            .init_resource::<crate::symbols::Symbols>()
            .init_resource::<crate::knack_icons::KnackIcons>()
            .init_resource::<Symbols>()
            .add_systems(
                Update,
                (team::fit, team::scroll).run_if(any_with_component::<ReportBody>),
            )
            .init_resource::<crate::controls::Bindings>()
            .add_systems(
                Update,
                (
                    publish_results.after(crate::battle_view::end_turn_and_delay_keys),
                    crate::trial::file.run_if(crate::battle_view::free),
                    show_results,
                )
                    .chain(),
            );
    }
}

/// Plain-text version of the report for callers without a UI.
pub fn report_lines(report: &MissionReport, names: &FactionNames) -> Vec<String> {
    let mut lines = heading(report);
    lines.extend(
        team::entries(report, None)
            .into_iter()
            .flat_map(team::Entry::lines),
    );
    lines.extend(
        consequences(report, names, None)
            .into_iter()
            .map(|d| d.text),
    );
    lines
}

fn heading(report: &MissionReport) -> Vec<String> {
    let mut lines = vec!["MISSION RESULTS".to_string(), String::new()];
    lines.push(format!(
        "Outcome: {}",
        match report.outcome {
            Some(Outcome::SquadWon) => "squad victorious",
            Some(Outcome::EnemyWon) => "squad lost",
            None => "unfinished",
        }
    ));
    lines.push(String::new());
    if let Some(field) = &report.field {
        lines[2] = if report.outcome == Some(Outcome::SquadWon) {
            "Contract won"
        } else {
            "Contract failed"
        }
        .into();
        if let Some(r) = field.early_ward {
            use crate::battle_view::early_ward::{outcome, record};
            lines[0] = "THE EARLY WARD  /  06:42".into();
            lines[1] = outcome(r);
            lines[3] = record(r);
        }
        if let Some(r) = field.shift {
            use crate::battle_view::shift::{outcome, record};
            lines[0] = "BELOW  /  THE THIRD SHIFT".into();
            lines[1] = outcome(r);
            lines[3] = record(r.shift).into();
        }
        if let Some(t) = field.taps {
            use crate::battle_view::passage::{evidence, identification, outcome};
            lines[0] = "TWO TAPS  /  CAISSON".into();
            lines[1] = format!(
                "Passengers safe · {}   /   {}",
                report.evacuated,
                identification(t)
            );
            lines[3] = format!("{}   /   {}", outcome(t), evidence(t));
        }
    }
    lines
}

/// One line of the report's figures, with the picture for what it counts.
struct Detail {
    mark: Option<Mark>,
    text: String,
}

impl Detail {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            mark: None,
            text: text.into(),
        }
    }

    fn symbol(symbol: Symbol, text: impl Into<String>) -> Self {
        Self {
            mark: Some(Mark::Symbol(symbol)),
            text: text.into(),
        }
    }

    /// The market owner has no crest, so its lines stay plain.
    fn faction(id: FactionId, text: impl Into<String>) -> Self {
        Self {
            mark: Mark::of(id),
            text: text.into(),
        }
    }
}

/// What a captive is called in reports and records.
pub fn kind_name(kind: sim::battle::UnitKind) -> &'static str {
    use sim::battle::UnitKind;
    match kind {
        UnitKind::Standard => "Gunman",
        UnitKind::Silt => "Silt",
        UnitKind::Window => "Window",
        UnitKind::Stoker(_) => "Stoker",
        UnitKind::Bulwark => "Bulwark",
        UnitKind::Vatborn => "Vatborn",
        UnitKind::Borer => "Borer",
        UnitKind::Husk(_) => "Husk",
        UnitKind::Murmuration => "Murmuration",
    }
}

/// "Silt ×2, Window", in the order they were met.
fn captives(report: &MissionReport) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for captive in &report.captives {
        let name = kind_name(captive.kind);
        match counts.iter_mut().find(|(n, _)| *n == name) {
            Some((_, count)) => *count += 1,
            None => counts.push((name, 1)),
        }
    }
    let names: Vec<_> = counts
        .into_iter()
        .map(|(name, count)| match count {
            1 => name.to_owned(),
            _ => format!("{name} ×{count}"),
        })
        .collect();
    names.join(", ")
}

/// "Marksman rifle", or "Marksman rifle ×2".
pub(crate) fn counted(item: sim::equipment::Item, count: u32) -> String {
    let name = crate::symbols::item_name(item);
    if count == 1 {
        name.into()
    } else {
        format!("{name} ×{count}")
    }
}

/// What the stores will miss and what is new to them. Ordinary issue never runs short, so
/// it is not listed.
pub(crate) fn gear_lines(gear: &sim::battle::GearReport) -> Vec<String> {
    let list = |heading: &str, lost: bool| {
        let items: Vec<_> = gear
            .changes
            .iter()
            .filter(|(item, change)| item.stock().is_some() && (**change < 0) == lost)
            .map(|(&item, change)| counted(item, change.unsigned_abs()))
            .collect();
        (!items.is_empty()).then(|| format!("{heading}  ·  {}", items.join(", ")))
    };
    let lines = [list("Gear lost", true), list("Gear recovered", false)];
    lines.into_iter().flatten().collect()
}

/// What a raid did to the Bureau's own building and staff.
fn house_losses(after: &sim::office::Aftermath) -> Vec<String> {
    let rooms: Vec<_> = after.wrecked.iter().map(|room| room.name()).collect();
    let mut lines = vec![
        if rooms.is_empty() {
            "No room was wrecked".into()
        } else {
            format!("Wrecked: {}", rooms.join(", "))
        },
        format!(
            "Staff killed {}  /  wounded {}",
            after.dead.len(),
            after.hurt.len()
        ),
    ];
    lines.push("Damage here costs no standing.".into());
    lines
}

/// Sections of figures, split by empty lines.
fn consequences(
    report: &MissionReport,
    names: &FactionNames,
    battle: Option<&sim::battle::Battle>,
) -> Vec<Detail> {
    let mut lines = Vec::new();
    if !report.captives.is_empty() {
        lines.push(Detail::symbol(
            Symbol::Restrained,
            format!("Taken alive  ·  {}", captives(report)),
        ));
        lines.push(Detail::plain(""));
    }
    let gear = report.gear.as_ref().map(gear_lines).unwrap_or_default();
    if !gear.is_empty() {
        lines.extend(gear.into_iter().map(Detail::plain));
        lines.push(Detail::plain(""));
    }
    // Nobody outside owns the office or hears about a fight in it.
    if let Some(after) = &report.raid {
        lines.extend(house_losses(after).into_iter().map(Detail::plain));
        return lines;
    }
    lines.extend(property(report, names));
    lines.push(Detail::plain(""));
    lines.extend(people(report, names, battle));
    lines.push(Detail::plain(""));
    lines.extend(attention(report));
    lines.push(Detail::plain(""));
    lines.extend(standing(report, names));
    lines
}

/// Whose property broke, and what that costs.
fn property(report: &MissionReport, names: &FactionNames) -> Vec<Detail> {
    let mut lines = vec![Detail::plain("Collateral damage by faction")];
    if report.collateral.is_empty() {
        lines.push(Detail::plain("  none"));
    }
    for (faction, value) in &report.collateral {
        lines.push(Detail::faction(
            *faction,
            format!("  {}: {}", names.name(*faction), value),
        ));
    }
    if !report.sabotage.is_empty() {
        lines.push(Detail::plain(
            "  Broken by the other side, not charged to us",
        ));
    }
    for (faction, value) in &report.sabotage {
        lines.push(Detail::faction(
            *faction,
            format!("    {}: {value}", names.name(*faction)),
        ));
    }
    for (owner, amount) in report.claims() {
        lines.push(Detail::symbol(
            Symbol::Funds,
            format!("  Compensation to {}: {amount}", names.name(owner)),
        ));
    }
    lines
}

/// Who saw it, who got out and who was hurt.
fn people(
    report: &MissionReport,
    names: &FactionNames,
    battle: Option<&sim::battle::Battle>,
) -> Vec<Detail> {
    let mut lines = vec![
        Detail::plain("Witnesses"),
        Detail::symbol(
            Symbol::Witness,
            format!(
                "  Citizens (lower city secrecy): {}",
                report.public_witnesses
            ),
        ),
    ];
    for (faction, count) in &report.faction_witnesses {
        lines.push(Detail::faction(
            *faction,
            format!(
                "  {} personnel (report to their faction): {}",
                names.name(*faction),
                count
            ),
        ));
    }
    lines.push(Detail::symbol(
        Symbol::Press,
        format!("  Press (count double): {}", report.press_witnesses),
    ));
    lines.push(Detail::plain(format!(
        "  Civilians evacuated: {}",
        report.evacuated
    )));
    for team in &report.teams {
        let status = sim::factions::FieldTeam {
            faction: team.faction,
            progress: team.progress,
        };
        let job = match (team.faction, team.progress) {
            (sim::prototype_map::BIOTECH_HOUSE, sim::factions::Progress::Assigned) => {
                "sheltered staff"
            }
            _ => status.status(),
        };
        lines.push(Detail::faction(
            team.faction,
            format!(
                "  {} · {} · {} lost · standing {}",
                names.name(team.faction),
                job,
                team.lost,
                signed(team.standing())
            ),
        ));
    }
    if let Some(contract) = report.protection {
        let result = if contract.fulfilled {
            "fulfilled · listed occupant safe"
        } else {
            "open · evacuation unconfirmed"
        };
        lines.push(Detail::faction(
            sim::sites::PAX,
            format!("  Pax {} · {result}", contract.tier.name()),
        ));
    }
    if report.civilians_hurt + report.civilians_dead > 0 {
        let deliberate = battle.map_or(0, |b| b.crowd().harmed_on_purpose() as u32);
        let accidental = report.civilians_hurt.saturating_sub(deliberate);
        lines.push(Detail::plain(format!(
            "  Injured {}  /  {accidental} accidental  /  {deliberate} deliberate  /  Dead {}  /  suppression cost {}",
            report.civilians_hurt, report.civilians_dead, report.injury_cost
        )));
    }
    if let Some(battle) = battle {
        let released = battle
            .crowd()
            .present()
            .iter()
            .filter(|c| c.down() == Some(sim::soldiers::Down::Restrained))
            .count();
        if released > 0 {
            let word = if released == 1 {
                "civilian"
            } else {
                "civilians"
            };
            lines.push(Detail::plain(format!(
                "  {released} {word} released to medics"
            )));
        }
    }
    if report.civilians_taken > 0 {
        lines.push(Detail::plain(format!(
            "  Missing {}  /  taken away by a gang",
            report.civilians_taken
        )));
    }
    if report.goods {
        lines.push(Detail::plain(format!(
            "  The Ferrymen's crate  /  +{} funds",
            sim::city::GOODS_FUNDS
        )));
    }
    lines
}

/// How much notice the mission drew.
fn attention(report: &MissionReport) -> [Detail; 3] {
    [
        Detail::symbol(
            Symbol::Scrutiny,
            format!(
                "Scrutiny: {} ({})",
                report.scrutiny,
                match report.scrutiny_band {
                    Band::Low => "low, cover-ups x1",
                    Band::Medium => "medium, cover-ups x1.5",
                    Band::High => "high, cover-ups x2",
                }
            ),
        ),
        Detail::symbol(
            Symbol::Funds,
            format!(
                "  Cost to cover up every witness: {}",
                report.cover_up_cost.saturating_sub(report.injury_cost)
            ),
        ),
        Detail::symbol(
            Symbol::Heat,
            format!(
                "  Adds {} to the district's heat, which fades a point a day",
                report.heat_added
            ),
        ),
    ]
}

/// What the host thinks of the Bureau now, and why.
fn standing(report: &MissionReport, names: &FactionNames) -> Vec<Detail> {
    let mut lines = Vec::new();
    let s = report.standing;
    let transfer = report
        .field
        .as_ref()
        .and_then(|f| f.early_ward)
        .map_or(0, |r| r.standing());
    lines.push(Detail::faction(
        s.faction,
        format!(
            "Standing with {} ({}): {}",
            names.name(s.faction),
            match s.stance {
                Stance::Requested => "requested the mission",
                Stance::Uninvited => "uninvited",
                Stance::Raid(raid) if raid.justified => "raided with cause",
                Stance::Raid(_) => "raided without cause",
            },
            signed(s.total().saturating_add(transfer))
        ),
    ));
    lines.push(Detail::plain(format!(
        "  {}: {}",
        if s.stance.raid().is_some() {
            "The raid"
        } else {
            "Outcome"
        },
        signed(s.from_outcome)
    )));
    lines.push(Detail::plain(format!(
        "  Damage to their property: {}",
        signed(s.from_collateral)
    )));
    if transfer != 0 {
        lines.push(Detail::plain(format!("  Patient transfer  +{transfer}")));
    }
    if s.from_deaths != 0 {
        lines.push(Detail::plain(format!(
            "  Civilian deaths  {}",
            signed(s.from_deaths)
        )));
    }
    if s.from_missing != 0 {
        lines.push(Detail::plain(format!(
            "  Civilians missing  {}",
            signed(s.from_missing)
        )));
    }
    lines
}

fn signed(n: i32) -> String {
    if n > 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}

/// Once the battle is decided, compute its report, once. Does nothing without a
/// `BattleSim`, so the results screen also works on its own.
pub fn publish_results(
    sim: Option<Res<BattleSim>>,
    paused: Option<Res<BattlePaused>>,
    playback: Option<Res<CombatPlayback>>,
    figures: Option<Res<UnitAssets>>,
    mut results: ResMut<MissionResults>,
    mut published: Local<Option<u64>>,
) {
    let Some(sim) = sim else { return };
    // On the city map, the last battle is over and already debriefed.
    if paused.is_some()
        || sim.shot_in_progress(playback.as_deref())
        || (figures.is_some() && sim.defeat_in_progress(playback.as_deref()))
    {
        return;
    }
    if *published == Some(sim.version()) && !results.is_changed() {
        return;
    }
    *published = Some(sim.version());
    let report = sim
        .battle()
        .and_then(|b| b.outcome())
        .map(|_| mission_report(sim.state(), sim.context()));
    if results.0 != report {
        results.0 = report;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct ReportAssets<'w> {
    server: Option<Res<'w, AssetServer>>,
    fonts: Option<Res<'w, Assets<Font>>>,
    portraits: Res<'w, crate::portraits::Portraits>,
    icons: Res<'w, crate::knack_icons::KnackIcons>,
    symbols: Res<'w, Symbols>,
}

/// The lines above the figures, and the contract they were for.
fn mission_heading(
    sim: Option<&BattleSim>,
    report: &MissionReport,
) -> (Vec<String>, Option<Symbol>) {
    let mut lines = heading(report);
    let mut contract = None;
    if let Some(b) = sim.and_then(BattleSim::battle)
        && let Some(search) = b.objective().search()
    {
        let safe = sim::objectives::Objective::evacuated(b);

        lines[0] = "THE MORNING SHIFT  /  INCIDENT 001".into();
        lines[1] = if search.contact {
            "Gallery searched  ·  Evacuation ordered"
        } else {
            "Gallery search incomplete"
        }
        .into();
        lines.splice(
            3..3,
            [
                format!("Arcade  ·  Bystanders safe  {safe}"),
                if sim.is_some_and(BattleSim::lost_tomas) {
                    "Bureau  ·  Tomas missing at the lift."
                } else {
                    "Inspection lift  ·  Came up empty, then stopped answering."
                }
                .into(),
                "Caisson  ·  Five workers unaccounted for. Departure log disputed.".into(),
            ],
        );
        if search.radio {
            lines.insert(
                6,
                "Duty radio  ·  Supervisor recognised a retired colleague.".into(),
            );
        }
    }

    if let Some(raid) = sim.and_then(|s| s.battle()?.raid()) {
        lines[0] = "MISSION RESULTS  /  Raid on the office".into();
        lines[2] = crate::battle_view::raid::outcome(raid, report.outcome);
    }

    if let Some(sim) = sim
        && let Some(location) = sim.location()
    {
        if let Some(b) = sim.battle() {
            let task = b.objective().task();
            lines[0] = match sim.raid() {
                Some(raid) => format!("RAID RESULTS  /  {}", raid.goal.name()),
                None => format!("MISSION RESULTS  /  {}", task.name()),
            };
            contract = Some(Symbol::contract(task));
        }
        lines[1] = format!("{} / {}", location.title(), location.address());
        if sim.bulwark_breach() {
            lines[0] = "MISSION RESULTS  /  Bulwark breach".into();
            contract = Some(Symbol::Bulwark);
        }
        if sim.vatborn_escape() {
            lines[0] = "MISSION RESULTS  /  Vatborn escape".into();
            contract = Some(Symbol::Vatborn);
            lines.insert(
                3,
                if report.outcome == Some(sim::battle::Outcome::SquadWon) {
                    "Body recovered · Standing below excludes the custody decision.".into()
                } else {
                    "Isolation wing lost · No body recovered.".into()
                },
            );
        }
        if let Some(contact) = sim.contact() {
            let result = if report.primary_complete() {
                "Rescued"
            } else {
                "Whereabouts unconfirmed"
            };
            lines[3] = format!(
                "{} · {result} · {}’s {}",
                contact.name(),
                contact.agent.name(),
                contact.relationship.to_lowercase()
            );
        }
    }
    (lines, contract)
}

/// Refresh the report when the outcome, filing, labels or window size change.
pub fn show_results(
    (sim, city): (Option<Res<BattleSim>>, Option<Res<crate::city::CityLayer>>),
    mut commands: Commands,
    results: Res<MissionResults>,
    (names, bindings): (Res<FactionNames>, Res<crate::controls::Bindings>),
    (panels, windows): (Query<Entity, With<ResultsPanel>>, Query<&Window>),
    assets: ReportAssets,
    mut last: Local<Option<(Vec2, Option<u64>)>>,
) {
    let size = windows
        .single()
        .map_or(Vec2::new(1280., 720.), Window::size);
    let trial = sim
        .as_deref()
        .filter(|s| s.battle().is_some_and(|b| b.trial().is_some()));
    let revision = (size, trial.map(BattleSim::version));
    if !results.is_changed()
        && !names.is_changed()
        && !bindings.is_changed()
        && *last == Some(revision)
    {
        return;
    }
    *last = Some(revision);
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Some(report) = &results.0 else {
        return;
    };
    let ReportAssets {
        server,
        fonts,
        portraits,
        icons,
        symbols,
    } = assets;
    let font = |path: &'static str| {
        server
            .as_ref()
            .filter(|_| fonts.is_some())
            .map(|s| s.load::<Font>(path))
            .unwrap_or_default()
    };
    let regular = font("fonts/FiraSans-Regular.ttf");
    let bold = font("fonts/FiraSans-Bold.ttf");
    // Leave room for the filing terms while the city panel lays itself out.
    let reserved = if trial.is_none() && report.has_testimony() {
        282.
    } else {
        198.
    };
    let mut lines = if let Some(sim) = trial {
        crate::trial::debrief(sim, report, &bindings)
    } else {
        let (mut lines, contract) = mission_heading(sim.as_deref(), report);
        let details = consequences(report, &names, sim.as_deref().and_then(BattleSim::battle));
        let mut rows = team::entries(report, sim.as_deref().and_then(BattleSim::contact));
        if !rows.is_empty() {
            if let Some(city) = &city
                && city.campaign.mission().is_some()
            {
                team::preview_ribbons(&mut rows, &city.campaign, report);
            }
            let assigned = city.as_ref().map(|c| portraits.assigned(&c.campaign));
            team::Sheet {
                portraits: assigned.as_ref().unwrap_or(&portraits),
                icons: &icons,
                symbols: &symbols,
                contract,
                regular,
                bold,
                size,
                reserved,
            }
            .draw(&mut commands, lines, details, rows);
            return;
        }
        lines.extend(details.into_iter().map(|d| d.text));
        lines.into_iter().map(|line| (None, line)).collect()
    };
    if size.y < 740. {
        lines.retain(|(_, s)| !s.is_empty());
    }
    let font_size = ((size.y - reserved) / (lines.len() as f32 * 1.35)).clamp(11., 18.);
    let label = |text| {
        (
            Text::new(text),
            TextFont::from_font_size(font_size).with_font(regular.clone()),
            TextColor(Color::srgb(0.92, 0.94, 0.9)),
        )
    };
    commands
        .spawn((
            ResultsPanel,
            GlobalZIndex(9),
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                top: px(12),
                max_width: px(size.x - 24.),
                padding: UiRect::all(px(10)),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.07, 0.1, 0.85)),
        ))
        .with_children(|p| {
            if trial.is_none() {
                p.spawn(label(
                    lines
                        .into_iter()
                        .map(|(_, line)| line)
                        .collect::<Vec<_>>()
                        .join("\n"),
                ));
                return;
            }
            for (key, line) in lines {
                if let Some(key) = key {
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(7),
                        ..default()
                    })
                    .with_children(|p| {
                        if size.y < 610. {
                            crate::keycap::compact(p, &bold, key);
                        } else {
                            crate::keycap::cap(p, &bold, key);
                        }
                        p.spawn(label(line));
                    });
                } else {
                    p.spawn(label(line));
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::results::StandingChange;

    #[test]
    fn only_gear_that_can_run_out_is_reported_lost_or_recovered() {
        use sim::equipment::{Armour, Item, MainWeapon};
        let changes = [
            (Item::Main(MainWeapon::Carbine), -2),
            (Item::Main(MainWeapon::MarksmanRifle), -1),
            (Item::Armour(Armour::Vest), 3),
            (Item::Armour(Armour::Plate), 2),
        ];
        let gear = sim::battle::GearReport {
            regarded: vec![],
            breaches: vec![],
            repairs: 0,
            replacements: 0,
            changes: changes.into(),
            parted: vec![],
        };
        assert_eq!(
            gear_lines(&gear),
            [
                "Gear lost  ·  Marksman rifle",
                "Gear recovered  ·  Plate armour ×2"
            ]
        );
    }

    fn report() -> MissionReport {
        MissionReport {
            assistance: vec![],
            gear: None,
            captives: vec![],
            encounters: Default::default(),
            field: None,
            soldiers: vec![],
            outcome: Some(Outcome::SquadWon),
            collateral: BTreeMap::from([(FactionId(1), 200), (FactionId(2), 300)]),
            sabotage: Default::default(),
            public_witnesses: 1,
            press_witnesses: 1,
            faction_witnesses: BTreeMap::from([(FactionId(2), 1)]),
            evacuated: 2,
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
                faction: FactionId(1),
                stance: Stance::Uninvited,
                from_outcome: 10,
                from_deaths: 0,
                from_missing: 0,
                from_collateral: -10,
            },
            scrutiny: 4,
            heat_added: 4,
            press_on_site: true,
            scrutiny_band: Band::Medium,
            cover_up_cost: 60,
        }
    }

    #[test]
    fn enemies_taken_alive_are_named_and_counted_by_kind() {
        use sim::battle::{Captive, UnitKind};
        let names = prototype_faction_names();
        let mut report = report();
        assert!(
            !report_lines(&report, &names)
                .join("\n")
                .contains("Taken alive")
        );
        report.captives = [UnitKind::Standard, UnitKind::Silt, UnitKind::Standard]
            .into_iter()
            .zip(10..)
            .map(|(kind, id)| Captive {
                unit: sim::turn::UnitId(id),
                kind,
                large: false,
            })
            .collect();
        assert!(
            report_lines(&report, &names).contains(&"Taken alive  ·  Gunman ×2, Silt".to_owned())
        );
    }

    #[test]
    fn debrief_distinguishes_new_knacks_from_partial_progress() {
        use sim::soldiers::Knacks;
        let before = Knacks::checked([5, 4, 0, 1, 0, 0, 0]).unwrap();
        let after = Knacks::checked([6, 4, 0, 2, 0, 0, 0]).unwrap();
        use sim::soldiers::Knack;
        assert_eq!(
            team::knack_gains(before, after),
            [
                (
                    Knack::Quickdraw,
                    "Quickdraw earned".into(),
                    team::Progress::Earned
                ),
                (Knack::Usher, "Usher 2/6".into(), team::Progress::Partial),
            ]
        );
        assert!(team::knack_gains(after, after).is_empty());
    }

    #[test]
    fn debrief_only_highlights_attainable_last_deeds() {
        use sim::soldiers::{Knack, Knacks};
        let before = Knacks::checked([6, 4, 2, 4]).unwrap();
        let near = Knacks::checked([6, 4, 2, 5]).unwrap();
        let closed = Knacks::checked([6, 4, 3, 5]).unwrap();
        assert_eq!(
            team::knack_gains(before, near),
            [(
                Knack::Usher,
                "Usher 5/6 · One away".into(),
                team::Progress::OneAway
            )]
        );
        assert!(
            team::knack_gains(before, closed)
                .iter()
                .all(|g| g.2 != team::Progress::OneAway)
        );
        assert!(team::knack_gains(near, near).is_empty());
    }

    #[test]
    fn debrief_shows_actual_mode_gains_and_progress_after_caps() {
        use sim::soldiers::{Proficiency, Roster, Service};
        let mut soldier = Roster::default().members()[0].soldier;
        soldier.proficiency.quick = 9;
        soldier.proficiency.aimed = 10;
        let mut r = report();
        r.soldiers.push(Service::returned_with_practice(
            soldier,
            4,
            false,
            Proficiency {
                quick: 2,
                aimed: 1,
                guard: 1,
            },
        ));
        let text = report_lines(&r, &FactionNames::default()).join("\n");
        assert!(text.contains("Quick +1 (10/10)   /   Guard +1 (1/10)"));
        assert!(!text.contains("Aimed +"));
    }

    #[test]
    fn lines_show_each_faction_by_name_and_explain_the_standing_change() {
        let names = FactionNames(BTreeMap::from([(FactionId(2), "Water monopoly".into())]));
        let lines = report_lines(&report(), &names);
        assert!(lines.contains(&"  Faction 1: 200".to_string()));
        assert!(lines.contains(&"  Water monopoly: 300".to_string()));
        assert!(lines.contains(&"  Compensation to Water monopoly: 30".to_string()));
        assert!(
            !lines
                .iter()
                .any(|l| l.contains("Compensation to Faction 1"))
        );
        assert!(lines.contains(&"  Water monopoly personnel (report to their faction): 1".into()));
        assert!(lines.contains(&"Standing with Faction 1 (uninvited): 0".into()));
        assert!(lines.contains(&"  Outcome: +10".into()));
        assert!(lines.contains(&"  Damage to their property: -10".into()));
        assert!(lines.contains(&"Scrutiny: 4 (medium, cover-ups x1.5)".into()));
        assert!(lines.contains(&"  Press (count double): 1".into()));
        assert!(lines.contains(&"  Cost to cover up every witness: 60".into()));
        assert!(
            lines.contains(&"  Adds 4 to the district's heat, which fades a point a day".into())
        );
    }

    #[test]
    fn pax_result_never_replaces_or_increments_the_evacuation_count() {
        let mut r = report();
        for fulfilled in [false, true] {
            r.protection = Some(sim::policing::ContractResult {
                tier: sim::policing::Tier::Gold,
                fulfilled,
            });
            let text = report_lines(&r, &FactionNames::default()).join("\n");
            assert!(text.contains("Civilians evacuated: 2"));
            assert_eq!(text.contains("Pax Gold · fulfilled"), fulfilled);
            assert_eq!(text.contains("Pax Gold · open"), !fulfilled);
        }
    }

    #[test]
    fn no_collateral_says_none() {
        let mut r = report();
        r.collateral.clear();
        let lines = report_lines(&r, &FactionNames::default());
        assert!(lines.contains(&"  none".to_string()));
    }
}
