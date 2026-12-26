//! Renders the prototype map with the results panel showing a sample report, saves one
//! screenshot, then exits. Used to look at the results screen without a battle:
//!   cargo run -p megacity-tactics --example results_screenshot -- <output-dir> [width height]

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::results::{MissionResults, ResultsPlugin, prototype_faction_names};
use megacity_tactics::{
    MapViewPlugin,
    battle_view::BattleSim,
    city::{CityLayer, CityPlugin},
};
use sim::battle::Outcome;
use sim::prototype_map::WATER_MONOPOLY;
use sim::prototype_map::prototype_map;
use sim::results::{Assistance, MissionContext, MissionReport, standing_change};

#[derive(Resource)]
struct Out(String);

fn sample_report(roster: &sim::soldiers::Roster, mission: MissionContext) -> MissionReport {
    let soldiers = roster
        .members()
        .iter()
        .enumerate()
        .map(|(i, member)| {
            use sim::soldiers::{Proficiency, Service};
            let earned = match i {
                0 => Proficiency {
                    quick: 2,
                    guard: 1,
                    ..Default::default()
                },
                1 => Proficiency {
                    aimed: 1,
                    ..Default::default()
                },
                _ => Proficiency::default(),
            };
            Service::returned_with_practice(
                member.soldier,
                earned.quick + earned.aimed + earned.guard,
                i == 4,
                earned,
            )
        })
        .collect();
    MissionReport {
        assistance: vec![Assistance::Stabilised {
            helper: roster.members()[0].soldier.id,
            patient: roster.members()[4].soldier.id,
        }],
        gear: None,
        captives: vec![
            sim::battle::Captive {
                unit: sim::turn::UnitId(12),
                kind: sim::battle::UnitKind::Standard,
                large: false,
            },
            sim::battle::Captive {
                unit: sim::turn::UnitId(13),
                kind: sim::battle::UnitKind::Silt,
                large: false,
            },
        ],
        encounters: Default::default(),
        field: None,
        soldiers,
        outcome: Some(Outcome::SquadWon),
        collateral: BTreeMap::from([(mission.district_owner, 200), (WATER_MONOPOLY, 300)]),
        sabotage: Default::default(),
        public_witnesses: 3,
        press_witnesses: 1,
        faction_witnesses: BTreeMap::from([(WATER_MONOPOLY, 1)]),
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
        standing: standing_change(mission, Some(Outcome::SquadWon), 200),
        scrutiny: 7,
        heat_added: 7,
        press_on_site: true,
        scrutiny_band: sim::scrutiny::Band::High,
        // 3 citizens, 1 faction witness and 1 press witness counting double: 6 x 10 x 2.
        cover_up_cost: 120,
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let mut args = std::env::args().skip(2).map(|s| s.parse::<u32>().unwrap());
    let resolution = (args.next().unwrap_or(1280), args.next().unwrap_or(720));
    let mut city = CityLayer::prototype();
    city.campaign.recruit().unwrap();
    city.campaign.recruit().unwrap();
    let district = city
        .campaign
        .districts()
        .iter()
        .find(|d| city.campaign.incident(d.id).is_some())
        .unwrap()
        .id;
    let plan = city.campaign.launch(district).unwrap();
    let mut sim = BattleSim::new(plan.start());
    sim.launch(plan);
    let report = sample_report(city.campaign.roster(), plan.context);
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: resolution.into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: megacity_tactics::asset_root().display().to_string(),
                    ..default()
                }),
        )
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
        })
        .add_plugins(ResultsPlugin)
        .insert_resource(city)
        .insert_resource(sim)
        .add_plugins(CityPlugin)
        .insert_resource(MissionResults(Some(report)))
        .insert_resource(prototype_faction_names())
        .insert_resource(Out(out))
        .add_systems(Update, drive)
        .run();
}

/// Frame 20: shoot. Frame 40: exit.
fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        20 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("{}/results.png", out.0)));
        }
        40 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
