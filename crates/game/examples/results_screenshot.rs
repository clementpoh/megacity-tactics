//! Renders the prototype map with the results panel showing a sample report, saves one
//! screenshot, then exits. Used to look at the results screen without a battle:
//!   cargo run -p megacity-tactics --example results_screenshot -- <output-dir>

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use megacity_tactics::MapViewPlugin;
use megacity_tactics::results::{FactionNames, MissionResults, ResultsPlugin};
use sim::battle::Outcome;
use sim::grid::FactionId;
use sim::prototype_map::prototype_map;
use sim::results::{MissionContext, MissionReport, Stance, standing_change};

#[derive(Resource)]
struct Out(String);

fn sample_report() -> MissionReport {
    let mission = MissionContext {
        district_owner: FactionId(1),
        stance: Stance::Uninvited,
    };
    let roster = sim::soldiers::Roster::default();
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
                i == 1,
                earned,
            )
        })
        .collect();
    MissionReport {
        assistance: vec![],
        encounters: Default::default(),
        field: None,
        soldiers,
        outcome: Some(Outcome::SquadWon),
        collateral: BTreeMap::from([(FactionId(1), 200), (FactionId(2), 300)]),
        public_witnesses: 3,
        press_witnesses: 1,
        faction_witnesses: BTreeMap::from([(FactionId(2), 1)]),
        evacuated: 2,
        teams: Vec::new(),
        protection: None,
        injury_cost: 0,
        civilians_hurt: 0,
        civilians_dead: 0,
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
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MapViewPlugin {
            grid: prototype_map(),
            focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
        })
        .add_plugins(ResultsPlugin)
        .insert_resource(MissionResults(Some(sample_report())))
        .insert_resource(FactionNames(BTreeMap::from([
            (FactionId(1), "District owner".to_string()),
            (FactionId(2), "Water monopoly".to_string()),
        ])))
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
