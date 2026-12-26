//! App entry point for Daymark: The Slumbering City.
//!
//! Wires plugins together. Game rules live in `sim`; the map view lives in the
//! `megacity_tactics` library (see AGENTS.md, "Architecture principles").

use bevy::prelude::*;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::city::CityPlugin;
use megacity_tactics::playtest::replay_file;
use megacity_tactics::results::{ResultsPlugin, prototype_faction_names};
use sim::battle::trial::TrialKind;
use sim::prototype_map::{prototype_map, prototype_state};
use sim::replay::state_hash;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut section = None;
    let mut morning = false;
    let mut opening = false;
    let mut trial = None;
    use megacity_tactics::playtest::Study;
    let mut study = None;
    let mut path = std::path::PathBuf::from("saves/campaign.json");
    let title = args.len() == 0;
    if let Some(flag) = args.next() {
        if flag == "--replay"
            && let Some(path) = args.next()
            && args.next().is_none()
        {
            let state = replay_file(path.as_ref())?;
            println!(
                "Replayed {} commands. State hash {:016x}",
                state.tick(),
                state_hash(&state)
            );
            return Ok(());
        }
        if flag == "--section"
            && let Some(id) = args.next()
            && args.next().is_none()
        {
            if id == "morning-shift" {
                morning = true;
            } else if id == "early-ward" {
                section = Some(megacity_tactics::playtest::early_ward());
            } else if id == "third-shift" {
                section = Some(megacity_tactics::playtest::third_shift());
            } else if id == "two-taps" {
                section = Some(megacity_tactics::playtest::two_taps());
            } else if id == "stoker" {
                study = Some(Study::Stoker);
            } else if id == "stoker-large" {
                study = Some(Study::LargeStoker);
            } else if id == "vatborn" {
                study = Some(Study::Vatborn);
            } else if id == "borer" {
                study = Some(Study::Borer);
            } else if id == "husk" {
                study = Some(Study::Husk);
            } else if id == "murmuration" {
                study = Some(Study::Murmuration);
            } else if id == "office" {
                study = Some(Study::Office);
            } else if id == "bulwark" {
                study = Some(Study::Bulwark);
            } else if id == "east-ward" {
                trial = Some((TrialKind::EastWard, None));
            } else if id == "last-tram" {
                trial = Some((TrialKind::LastTram, None));
            } else if id == "orchard" {
                study = Some(Study::Orchard);
            } else if id == "dry-ledger" {
                trial = Some((TrialKind::DryLedger, None));
            } else {
                let (_, plan) = megacity_tactics::playtest::sections()
                    .find(|(name, _)| id == *name)
                    .ok_or_else(|| {
                        std::io::Error::other(concat!(
                            "choose a section with --section ",
                            "senate|amarant|caisson|residence|market|excavation|pax|stoker|stoker-large|bulwark|vatborn|borer|husk|murmuration|office|east-ward|last-tram|dry-ledger|orchard|morning-shift|two-taps|third-shift|early-ward"
                        ))
                    })?;
                section = Some(plan);
            }
        } else if (flag == "--resume-ward" || flag == "--resume-tram" || flag == "--resume-ledger")
            && let Some(file) = args.next()
            && args.next().is_none()
        {
            let kind = if flag == "--resume-ward" {
                TrialKind::EastWard
            } else if flag == "--resume-ledger" {
                TrialKind::DryLedger
            } else {
                TrialKind::LastTram
            };
            trial = Some((kind, Some(std::path::PathBuf::from(file))));
        } else if (flag == "--campaign" || flag == "--opening")
            && let Some(file) = args.next()
            && args.next().is_none()
        {
            opening = flag == "--opening";
            path = file.into();
        } else {
            return Err(std::io::Error::other(
                "usage: megacity-tactics [--replay <file> | --campaign <save-file> | --opening <save-file> | --section <name> | --resume-ward <recording> | --resume-tram <recording> | --resume-ledger <recording>]",
            ));
        }
    }

    let mut app = App::new();
    let keys = megacity_tactics::controls::Bindings::load("saves/controls.json".into())
        .unwrap_or_else(|err| {
            eprintln!("Cannot load saves/controls.json ({err}). Using session defaults.");
            default()
        });
    app.insert_resource(keys);
    let (settings, problem) =
        megacity_tactics::settings::Settings::load("saves/settings.json".into());
    if let Some(problem) = problem {
        eprintln!("Cannot load saves/settings.json ({problem}). Using the defaults.");
    }
    app.insert_resource(settings);
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: megacity_tactics::asset_root()
                    .to_string_lossy()
                    .into_owned(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Daymark: The Slumbering City".into(),
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(MapViewPlugin {
        grid: prototype_map(),
        focus: megacity_tactics::camera::start_focus(&sim::prototype_map::prototype_units()),
    })
    .add_plugins(BattlePlugin {
        state: prototype_state(),
        enemy_delay: std::time::Duration::from_millis(350),
    })
    .add_plugins(megacity_tactics::AmbiencePlugin)
    // Shows the results panel once the battle sets `MissionResults`.
    .add_plugins(ResultsPlugin)
    .insert_resource(prototype_faction_names());
    app.world_mut()
        .resource_mut::<BattleSim>()
        .record_to("playtests".into());
    if morning {
        app.add_plugins(megacity_tactics::battle_view::MorningShiftPlugin);
    } else if let Some((kind, file)) = trial {
        let fog = app
            .world_mut()
            .resource_mut::<BattleSim>()
            .launch_trial(kind, file.as_deref())?;
        app.insert_resource(fog);
    } else if let Some(study) = study {
        app.world_mut()
            .resource_mut::<BattleSim>()
            .launch_study(study);
    } else if let Some(plan) = section {
        app.world_mut().resource_mut::<BattleSim>().launch(plan);
    } else {
        app.add_plugins(CityPlugin);
        if title {
            app.add_plugins(megacity_tactics::city::TitlePlugin("saves".into()));
        } else {
            use megacity_tactics::saves;
            saves::install_seeded(&mut app, path, opening, saves::fresh_seed())?;
        }
    }
    app.run();
    Ok(())
}
