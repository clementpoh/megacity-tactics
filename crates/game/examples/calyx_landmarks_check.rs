//! Capture Daymark, the tour, an incident file, mail, the headquarters and a Hub deployment.
//! Run with `cargo run --example calyx_landmarks_check -- <directory> [width height]`.
//! Append `orchard` for the opening, both decks, four details and a live descent.
//! Use "morning-shift" for the investigation and search, or "personnel" for hiring and squad review.
//! Use `raid` for a building file that offers raids, the squad review and the first turn.
//! Use `cases` for the first case of four campaigns, each with the painting of its place.
//! Append `sections` after the dimensions for all tactical views, or `pax` for the evacuation.
//! Use `vigil` to inspect headquarters before, during and after restoration.
//! Use `vigil-dig` for excavation, the underground tour, raid damage and a repair.
//! Use `vigil-motion` for Dispatch, the kettle and the tanks at 30 fps.
//! Use `boulevards` for a 14-second city flyover at 30 fps.
//! Use `wards` for a quiet city, one in trouble and a day passing over it at 10 fps.
//! Use `disclosure` with a fresh directory for the filing desk and its final record.
//! Use `title` with a fresh output directory for the menu, settings, briefing and first tram stop.
//! Use `catalogue` for the card catalogue with nothing met, then with full creature cards.
//! Use `exhibits` with a square size for the Catalogue's carbine and water stills.
//! Use `spills` the same way for its other hazards, or `spills-motion` to film them.
//! Use `playtests` for city and trial controls, including a remapped shortcut.
//! Use `amarant` to see the Glasshouse deployment and both terrain views.
//! Use `areas` for one front section per area in registry order, or `audit` to hide the HUD.
//! Use `underground` for the front section of every area below street level.
//! Use `streets` for the flats, the shops and Pump Street.
//! Use `civic` for every other front section at or above street level.
//! Frame 0 of each set uses normal fog. Frames 1 and 2 are terrain studies.
//! Use `cutaways` for the seven studies with fog on throughout. Compare
//! the opening, a reverse angle toward the squad and explicit Page Up.
//! Use `floors` to step down through every deck in both wings of each area.
//! Use `finishes` for the opening, full section, top deck detail and entry-floor detail.
//! Use `inlays` for the eight new approach patterns in both wings.
//! Use `readability` for both wings with fog, reverse views and explicit floor selection.
//! Use `glasshouse` for fixed street, gallery, overview and damage comparisons.
//! Use `glasshouse-window` for a staged daylight reveal at 30 fps.
//! Use `reserve-live` for all six Reserve entrances, `banking`, `offices` or `vault` for details.
//! Use `amarant-live` for both wings of the lab and terraces, `laboratory` or `terraces` for details.
//! Use `panorama-live` for all four entrances, `studio` or `transmission` for details.
//! Use `depths-live` for the Caisson halls and dig entrances, `halls` or `excavation` for details.
//! Use `wellspring-live` for both wings of the control hall and substation, `control` or `substation` for details.
//! Use `waterworks-live` for all four wings, `reservoir` or `treatment` for details.
//! Append `-line` to either detail mode for a short film.
//! Use `factory-live` for both wings, `factory` for fixed views or `factory-line` for the film.
//! Use `ward` for East Ward close views, `ward-live` for the rescue and `ward-rounds` for the film.
//! Use `market` and `market-front` for Pump Street, append `-live` for gameplay or use `market-scale` and `market-gate` for the films.
//! Use `residence` for the East apartments, `residence-live` for infiltration, or `residence-breakfast` for the film.
//! Use `caisson` for the lift junction, `caisson-live` for the rescue or `caisson-shift` for the film.
//! Use `senate` for the chamber study or `senate-live` for the evacuation.
//! Use `senate-vote` for the staged roll call at 30 fps.
//! Use `motion` for a 30 fps inspection reel of moving scenery and damage.
//! Use `fixtures` for before, midpoint and settled frames of five interactions.
//! Use `profile` for CSV frame intervals (area, levels, view, samples, mean, median, p95 in ms).
//! Add a section name to time only that one, for example `profile caisson`.
//! Use `atlas`, `atlas-detail` and `atlas-time` for both wings, optionally followed by a location key.
//! Use `atlas-preview` for the tile cursor and `atlas-stories` for authored scenarios.
//! Use `atlas-city` and `atlas-city-time` for all nine landmarks and district conditions.
//! Use `profile-window <section>` for actual window timing including an orbit.
//! Use `orbit <section>` for 90 HUD frames and `market-break` or `glasshouse-break` for damage.
//! The offscreen target keeps the capture size independent of display scaling.

#[path = "calyx_landmarks_check/atlas.rs"]
mod atlas;
#[path = "calyx_landmarks_check/boulevards.rs"]
mod boulevards;
#[path = "calyx_landmarks_check/caisson.rs"]
mod caisson;
#[path = "calyx_landmarks_check/catalogue.rs"]
mod catalogue;
#[path = "calyx_landmarks_check/exhibits.rs"]
mod exhibits;
#[path = "calyx_landmarks_check/glasshouse.rs"]
mod glasshouse;
#[path = "calyx_landmarks_check/market.rs"]
mod market;
#[path = "calyx_landmarks_check/motion.rs"]
mod motion;
#[path = "calyx_landmarks_check/profile.rs"]
mod profile;
#[path = "calyx_landmarks_check/residence.rs"]
mod residence;
#[path = "calyx_landmarks_check/senate.rs"]
mod senate;
#[path = "calyx_landmarks_check/spills.rs"]
mod spills;
#[path = "calyx_landmarks_check/vigil.rs"]
mod vigil;
#[path = "calyx_landmarks_check/ward.rs"]
mod ward;
#[path = "calyx_landmarks_check/wards.rs"]
mod wards;
#[path = "calyx_landmarks_check/works.rs"]
mod works;

use bevy::{
    camera::{RenderTarget, ShadowLodOrigin},
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
};
use megacity_tactics::{
    MapViewPlugin,
    battle_view::BattlePlugin,
    city::{CityLayer, CityPlugin},
    results::{ResultsPlugin, prototype_faction_names},
};
use sim::prototype_map::{prototype_map, prototype_state};

#[derive(Resource)]
struct Output(std::path::PathBuf);

fn main() {
    let mut args = std::env::args().skip(1);
    let out = std::path::PathBuf::from(args.next().expect("output directory"));
    std::fs::create_dir_all(&out).expect("create screenshot directory");
    let width = args
        .next()
        .map_or(1440, |v| v.parse::<u32>().expect("width"));
    let height = args
        .next()
        .map_or(810, |v| v.parse::<u32>().expect("height"));
    let mode = args.next();
    let mut app = App::new();
    app.insert_resource(Output(out));
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: megacity_tactics::asset_root().display().to_string(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: (width, height).into(),
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(MapViewPlugin {
        grid: prototype_map(),
        focus: (3., 3.),
    })
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f32(1. / 30.),
    ));
    if !matches!(
        mode.as_deref(),
        Some("profile-window" | "atlas-time" | "atlas-city-time")
    ) {
        app.add_systems(PostStartup, setup);
    }
    if mode.as_deref() == Some("atlas-detail") {
        atlas::setup(&mut app, "atlas-detail", args.next().as_deref());
        app.run();
        return;
    }
    if matches!(mode.as_deref(), Some("market-break" | "glasshouse-break")) {
        app.insert_resource(BreakFilm);
        if mode.as_deref() == Some("market-break") {
            market::setup(&mut app, "market");
        } else {
            glasshouse::setup(&mut app, false);
        }
        app.run();
        return;
    }
    if let Some((area, film)) = mode.as_deref().and_then(works::study) {
        works::setup(&mut app, area, film);
        app.run();
        return;
    }
    if matches!(mode.as_deref(), Some("ward" | "ward-rounds")) {
        ward::setup(&mut app, mode.as_deref() == Some("ward-rounds"));
        app.run();
        return;
    }
    if let Some(mode @ ("market" | "market-front" | "market-scale" | "market-gate")) =
        mode.as_deref()
    {
        market::setup(&mut app, mode);
        app.run();
        return;
    }
    if matches!(mode.as_deref(), Some("residence" | "residence-breakfast")) {
        residence::setup(&mut app, mode.as_deref() == Some("residence-breakfast"));
        app.run();
        return;
    }
    if matches!(mode.as_deref(), Some("caisson" | "caisson-shift")) {
        caisson::setup(&mut app, mode.as_deref() == Some("caisson-shift"));
        app.run();
        return;
    }
    if matches!(mode.as_deref(), Some("glasshouse" | "glasshouse-window")) {
        glasshouse::setup(&mut app, mode.as_deref() == Some("glasshouse-window"));
        app.run();
        return;
    }
    if matches!(mode.as_deref(), Some("senate" | "senate-vote")) {
        senate::setup(&mut app, mode.as_deref() == Some("senate-vote"));
        app.run();
        return;
    }
    if mode.as_deref() == Some("exhibits") {
        exhibits::setup(&mut app);
        app.run();
        return;
    }
    if let Some(mode @ ("spills" | "spills-motion")) = mode.as_deref() {
        spills::setup(&mut app, mode == "spills-motion");
        app.run();
        return;
    }
    if mode.as_deref() == Some("fixtures") {
        motion::fixtures(&mut app);
        app.run();
        return;
    }
    if mode.as_deref() == Some("motion") {
        motion::setup(&mut app);
        app.run();
        return;
    }
    app.add_plugins(BattlePlugin {
        state: prototype_state(),
        enemy_delay: std::time::Duration::from_millis(350),
    })
    .add_plugins(ResultsPlugin)
    .insert_resource(prototype_faction_names());
    if let Some(
        mode @ ("atlas" | "atlas-stories" | "atlas-preview" | "atlas-orbit" | "atlas-time"
        | "atlas-city" | "atlas-city-time"),
    ) = mode.as_deref()
    {
        atlas::setup(&mut app, mode, args.next().as_deref());
    } else if mode.as_deref() == Some("catalogue") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            catalogue::drive
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("ward-live") {
        ward::live(&mut app);
    } else if mode.as_deref() == Some("morning-shift") {
        app.add_plugins(megacity_tactics::battle_view::MorningShiftPlugin)
            .add_systems(PreUpdate, morning_shift.after(bevy::input::InputSystems));
    } else if matches!(mode.as_deref(), Some("two-taps" | "third-shift")) {
        let mission = if mode.as_deref() == Some("third-shift") {
            megacity_tactics::playtest::third_shift()
        } else {
            megacity_tactics::playtest::two_taps()
        };
        app.world_mut()
            .resource_mut::<megacity_tactics::battle_view::BattleSim>()
            .launch(mission);
        app.add_systems(PreUpdate, passage.after(bevy::input::InputSystems));
    } else if mode.as_deref() == Some("orchard") {
        app.world_mut()
            .resource_mut::<megacity_tactics::battle_view::BattleSim>()
            .launch_study(megacity_tactics::playtest::Study::Orchard);
        app.init_resource::<Study>()
            .add_systems(PreUpdate, orchard_tour.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                study.after(megacity_tactics::fog::apply_terrain_fog),
            );
    } else if mode.as_deref() == Some("personnel") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            personnel
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("raid") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            raid.after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("cases") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            cases
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("orbit") {
        let name = args.next().expect("section");
        let (_, plan) = megacity_tactics::playtest::sections()
            .find(|(id, _)| *id == name)
            .expect("unknown section");
        app.world_mut()
            .resource_mut::<megacity_tactics::battle_view::BattleSim>()
            .launch(plan);
        app.add_systems(PreUpdate, orbit.after(bevy::input::InputSystems));
    } else if matches!(mode.as_deref(), Some("profile" | "profile-window")) {
        profile::setup(
            &mut app,
            args.next().as_deref(),
            mode.as_deref() == Some("profile-window"),
        );
    } else if matches!(
        mode.as_deref(),
        Some(
            "pax"
                | "factory-live"
                | "waterworks-live"
                | "amarant-live"
                | "panorama-live"
                | "depths-live"
                | "wellspring-live"
                | "reserve-live"
                | "caisson-live"
                | "market-live"
                | "market-front-live"
                | "residence-live"
                | "senate-live"
                | "amarant"
                | "sections"
                | "areas"
                | "underground"
                | "streets"
                | "civic"
                | "audit"
                | "cutaways"
                | "floors"
                | "finishes"
                | "inlays"
                | "readability"
        )
    ) {
        let readability = matches!(mode.as_deref(), Some("readability" | "inlays"));
        let floors = mode.as_deref() == Some("floors");
        let finishes = mode.as_deref() == Some("finishes");
        let works = matches!(
            mode.as_deref(),
            Some(
                "factory-live"
                    | "waterworks-live"
                    | "amarant-live"
                    | "panorama-live"
                    | "depths-live"
                    | "wellspring-live"
                    | "reserve-live"
            )
        );
        let plans = if finishes {
            use sim::sites::Area::*;
            megacity_tactics::playtest::areas()
                .filter(|p| {
                    matches!(
                        p.location.area(),
                        Assembly
                            | Control
                            | Banking
                            | Aqueduct
                            | Glasshouse
                            | Security
                            | Studio
                            | Nave
                            | Excavation
                            | Hospital
                            | Factory
                            | Residence
                            | Shop
                    )
                })
                .collect()
        } else if floors || readability || works {
            megacity_tactics::playtest::areas()
                .filter(|p| match mode.as_deref() {
                    Some("inlays") => {
                        use sim::sites::Area::*;
                        matches!(
                            p.location.area(),
                            Observatory
                                | Security
                                | Studio
                                | Transmission
                                | Access
                                | Halls
                                | Excavation
                                | Plaza
                        )
                    }
                    Some("factory-live") => p.location.area() == sim::sites::Area::Factory,
                    Some("reserve-live") => p.location.building() == sim::sites::Building::Reserve,
                    Some("amarant-live") => matches!(
                        p.location.area(),
                        sim::sites::Area::Laboratory | sim::sites::Area::Beds
                    ),
                    Some("panorama-live") => {
                        p.location.building() == sim::sites::Building::Panorama
                    }
                    Some("depths-live") => matches!(
                        p.location.area(),
                        sim::sites::Area::Halls | sim::sites::Area::Excavation
                    ),
                    Some("wellspring-live") => matches!(
                        p.location.area(),
                        sim::sites::Area::Control | sim::sites::Area::Substation
                    ),
                    Some("waterworks-live") => matches!(
                        p.location.area(),
                        sim::sites::Area::Reservoir | sim::sites::Area::Treatment
                    ),
                    _ => true,
                })
                .flat_map(|plan| {
                    plan.location
                        .building()
                        .locations()
                        .filter(move |site| site.area() == plan.location.area())
                        .map(move |location| sim::city::MissionPlan { location, ..plan })
                })
                .collect()
        } else if matches!(mode.as_deref(), Some("areas" | "audit")) {
            megacity_tactics::playtest::areas().collect()
        } else if mode.as_deref() == Some("market-front-live") {
            megacity_tactics::playtest::areas()
                .filter(|p| p.location.area() == sim::sites::Area::Market)
                .collect()
        } else if mode.as_deref() == Some("streets") {
            use sim::sites::Area::*;
            megacity_tactics::playtest::areas()
                .filter(|p| matches!(p.location.area(), Residence | Shop | Market))
                .collect()
        } else if mode.as_deref() == Some("civic") {
            use sim::sites::Architecture::{Arcade, Residential};
            megacity_tactics::playtest::areas()
                .filter(|p| {
                    p.location.floor() >= 0
                        && !matches!(p.location.area().architecture(), Residential | Arcade)
                })
                .collect()
        } else if mode.as_deref() == Some("underground") {
            megacity_tactics::playtest::areas()
                .filter(|p| p.location.floor() < 0)
                .collect()
        } else {
            megacity_tactics::playtest::sections()
                .filter(|(name, _)| match mode.as_deref() {
                    Some("market-live") => *name == "market",
                    Some("residence-live") => *name == "residence",
                    Some("caisson-live") => *name == "caisson",
                    Some("senate-live") => *name == "senate",
                    Some(only @ ("amarant" | "pax")) => *name == only,
                    _ => true,
                })
                .map(|(_, p)| p)
                .collect()
        };
        if mode.as_deref() == Some("audit") {
            app.add_systems(
                PostUpdate,
                hide_hud.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
        }
        app.insert_resource(Tour {
            plans,
            finishes,
            floors,
            cutaways: readability
                || works
                || matches!(mode.as_deref(), Some("cutaways" | "market-front-live")),
        });
        app.add_systems(PreUpdate, tour.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                study.after(megacity_tactics::fog::apply_terrain_fog),
            );
    } else if matches!(mode.as_deref(), Some("vigil" | "vigil-motion")) {
        if mode.as_deref() == Some("vigil-motion") {
            app.insert_resource(vigil::Reel);
        }
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            vigil::run
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("vigil-dig") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            vigil::dig
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("wards") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            wards::run
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode.as_deref() == Some("boulevards") {
        boulevards::setup(&mut app);
    } else if matches!(mode.as_deref(), Some("title" | "disclosure")) {
        if mode.as_deref() == Some("disclosure") {
            app.insert_resource(DisclosureTour);
        }
        let saves = app.world().resource::<Output>().0.join("saves");
        app.add_plugins((CityPlugin, megacity_tactics::city::TitlePlugin(saves)))
            .add_systems(
                PreUpdate,
                title
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
    } else if mode.as_deref() == Some("playtests") {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            playtests
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else {
        app.add_plugins(CityPlugin).add_systems(
            PreUpdate,
            drive
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    }
    app.run();
}

// Keep the ordinary deployment, fog and movement overlays. Only hide the UI roots.
fn hide_hud(mut roots: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>) {
    for mut visibility in &mut roots {
        *visibility = Visibility::Hidden;
    }
}

#[derive(Resource)]
struct BreakFilm;

fn orbit(
    mut frame: Local<usize>,
    mut target: ResMut<megacity_tactics::camera::CameraTarget>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    let n = *frame;
    *frame += 1;
    match n {
        45..135 => {
            if (54..=125).contains(&n) {
                target.rig.rotate(std::f32::consts::PI / 72.);
            }
            capture(&mut commands, &camera, &out, n - 45);
        }
        135.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

#[derive(Resource)]
struct Tour {
    plans: Vec<sim::city::MissionPlan>,
    cutaways: bool,
    finishes: bool,
    floors: bool,
}

#[derive(Resource, Default)]
struct Study(bool);

fn study(
    mode: Option<Res<Study>>,
    mut cells: Query<(&megacity_tactics::CellPos, &mut Visibility)>,
    view: Res<megacity_tactics::View>,
) {
    if mode.is_some_and(|m| m.0) {
        for (p, mut vis) in &mut cells {
            if view.0.shows(p.0.z) {
                *vis = Visibility::Inherited;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn tour(
    tour: Res<Tour>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut frame: Local<usize>,
    mut section: Local<usize>,
    pending: Query<(), With<Screenshot>>,
    mut sim: ResMut<megacity_tactics::battle_view::BattleSim>,
    mut commands: Commands,
    mut target: ResMut<megacity_tactics::camera::CameraTarget>,
    mut view: ResMut<megacity_tactics::View>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    let n = *frame;
    *frame += 1;
    let index = *section;
    let Some(&plan) = tour.plans.get(index) else {
        // The last deck may still be in the GPU readback queue.
        if pending.is_empty() {
            exit.write(AppExit::Success);
        }
        return;
    };
    let levels = usize::from(plan.location.levels());
    let duration = if tour.floors {
        2 + 26 * levels
    } else if tour.finishes {
        122
    } else {
        106
    };
    if *frame == duration {
        *frame = 0;
        *section += 1;
    }
    match n {
        0 => {
            println!(
                "Area {index} | {} | {} | {:?} | {} | {levels}",
                plan.location.area().name(),
                plan.location.title(),
                plan.location.wing(),
                plan.location.address()
            );
            commands.insert_resource(Study(false));
            sim.launch(plan);
        }
        _ if tour.floors => {
            let level = levels - 1 - (n.saturating_sub(2) / 26);
            if n == 2 {
                commands.insert_resource(Study(true));
                target.focus = (12., 11.);
                target.rig = default();
                target.rig.zoom(10.);
                view.0 = view.0.at(u8::MAX);
                keys.press(KeyCode::PageUp);
            } else if n > 2 && (n - 2).is_multiple_of(26) {
                keys.press(KeyCode::PageDown);
            } else if n % 26 == 3 {
                keys.release(KeyCode::PageUp);
                keys.release(KeyCode::PageDown);
            } else if n > 2 && n % 26 == 1 {
                capture(&mut commands, &camera, &out, index * 10 + level);
            }
        }
        _ if tour.finishes => match n {
            32 | 60 | 88 | 116 => capture(&mut commands, &camera, &out, index * 10 + (n - 32) / 28),
            33 => {
                commands.insert_resource(Study(true));
                target.focus = (12., 11.);
                target.rig = default();
                target.rig.zoom(10.);
                view.0 = view.0.at(u8::MAX);
                keys.press(KeyCode::PageUp);
            }
            34 => keys.release(KeyCode::PageUp),
            61 => {
                target.focus = (
                    if levels == 2 {
                        18.
                    } else if levels == 3 {
                        10.
                    } else if levels == 4 {
                        15.
                    } else {
                        6.
                    },
                    7.,
                );
                target.rig.zoom(-10.);
            }
            89 => {
                view.0 = view.0.at(0);
                target.focus = (12., 5.);
                target.rig = default();
                target.rig.rotate(std::f32::consts::FRAC_PI_2);
                target.rig.zoom(-1.);
            }
            _ => {}
        },
        39 => capture(&mut commands, &camera, &out, index * 10),
        40 if tour.cutaways => {
            target.rig.rotate(std::f32::consts::PI);
        }
        40 => {
            commands.insert_resource(Study(true));
            target.focus = (12., 12.);
            target.rig.zoom(9.);
        }
        69 => capture(&mut commands, &camera, &out, index * 10 + 1),
        70 if tour.cutaways => {
            view.0 = view.0.at(u8::MAX);
            keys.press(KeyCode::PageUp);
        }
        71 if tour.cutaways => keys.release(KeyCode::PageUp),
        70 => {
            view.0 = view.0.at(0);
            target.rig.rotate(std::f32::consts::FRAC_PI_2);
            target.rig.zoom(-3.);
        }
        99 => capture(&mut commands, &camera, &out, index * 10 + 2),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn orchard_tour(
    mut frame: Local<usize>,
    pending: Query<(), With<Screenshot>>,
    mut commands: Commands,
    mut target: ResMut<megacity_tactics::camera::CameraTarget>,
    mut view: ResMut<megacity_tactics::View>,
    mut reveal: ResMut<Study>,
    mut gizmos: ResMut<GizmoConfigStore>,
    mut sim: ResMut<megacity_tactics::battle_view::BattleSim>,
    mut hud: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    let n = *frame;
    *frame += 1;
    // Leave the ordinary controls and visibility intact for both live frames.
    if matches!(n, 46 | 226) {
        for (_, config, _) in gizmos.iter_mut() {
            config.enabled = n == 226;
        }
    }
    if (46..=225).contains(&n) {
        for mut vis in &mut hud {
            *vis = Visibility::Hidden;
        }
    }
    match n {
        45 | 75 | 105 | 135 | 165 | 195 | 225 => {
            capture(&mut commands, &camera, &out, (n - 45) / 30)
        }
        46 | 76 | 106 | 136 | 166 | 196 => {
            reveal.0 = true;
            let (level, focus, yaw, zoom) = match n {
                46 => (1, (9., 6.8), -2.68, 7.1),
                76 => (0, (8.7, 8.3), -2.45, 3.8),
                106 => (1, (9.9, 1.7), -2.14, 0.),
                136 => (0, (8.7, 11.5), -2.68, -1.),
                166 => (1, (3.3, -0.05), -2.75, -1.5),
                _ => (1, (8.95, 2.56), -2.81, -0.65),
            };
            view.0 = view.0.at(level);
            target.focus = focus;
            target.rig = default();
            target.rig.rotate(yaw);
            target.rig.zoom(zoom);
        }
        226 => {
            reveal.0 = false;
            sim.restart();
        }
        228 => {
            for (x, y) in [(5, 3), (6, 4), (7, 5)] {
                sim.send(sim::battle::Command::Move {
                    unit: sim::turn::UnitId(1),
                    to: sim::grid::GridPos { x, y, z: 1 },
                });
                assert_eq!(sim.refusal(), None);
            }
        }
        260..=265 => sim.send(sim::battle::Command::EndTurn),
        300 => {
            sim.send(sim::battle::Command::Interact {
                unit: sim::turn::UnitId(1),
                at: sim::orchard::LIFT,
            });
            assert_eq!(sim.refusal(), None);
        }
        343 => {
            assert_eq!(view.0.focused_level(), Some(0));
            capture(&mut commands, &camera, &out, 7);
        }
        _ if n > 343 && pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
    window: Single<&Window>,
) {
    let mut image = Image::new_target_texture(
        window.width() as u32,
        window.height() as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    commands.entity(*camera).insert((
        RenderTarget::Image(images.add(image).into()),
        IsDefaultUiCamera,
        ShadowLodOrigin,
    ));
}

#[derive(Resource)]
struct DisclosureTour;

fn title(
    mut window: Single<&mut Window>,
    (mut keys, mut mouse): (
        ResMut<ButtonInput<KeyCode>>,
        ResMut<ButtonInput<MouseButton>>,
    ),
    mut frame: Local<usize>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    (out, disclosure): (Res<Output>, Option<Res<DisclosureTour>>),
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    if disclosure.is_some() {
        match *frame {
            46 | 48 | 58 | 62 => keys.press(KeyCode::ArrowDown),
            52 | 54 | 104 => keys.press(KeyCode::ArrowUp),
            50 | 56 | 60 | 80 | 106 => keys.press(KeyCode::Enter),
            84 | 102 => {
                // Preview Panorama, then click File report on the logical render target.
                let size = window.size();
                let scale = (size.y / 700.).min(size.x / 1040.);
                let offset = if *frame == 84 {
                    Vec2::new(-308., 0.)
                } else {
                    Vec2::new(339., 259.)
                };
                window.set_physical_cursor_position(Some((size * 0.5 + offset * scale).as_dvec2()));
                mouse.press(MouseButton::Left);
            }
            85 | 103 => mouse.reset_all(),
            75 | 97 | 119 => capture(&mut commands, &camera, &out, *frame),
            130 => {
                exit.write(AppExit::Success);
            }
            _ => {}
        }
        return;
    }
    match *frame {
        48 | 95 | 117 | 137 | 149 | 161 | 195 => capture(&mut commands, &camera, &out, *frame),
        98 => keys.press(KeyCode::ArrowDown),
        100 => keys.press(KeyCode::Enter),
        119 => keys.press(KeyCode::Escape),
        125 => {
            // setup() renders into an image at logical resolution, even on Retina.
            let size = window.size();
            let scale = (size.y / 720.).min(size.x / 880.).max(0.35);
            let point = Vec2::new(
                (size.x * 0.245).max(226. * scale),
                size.y * 0.5 + 23. * scale,
            );
            window.set_physical_cursor_position(Some(point.as_dvec2()));
            mouse.press(MouseButton::Left);
        }
        126 => mouse.reset_all(),
        // Read the three pages of the briefing.
        139 | 151 | 163 => keys.press(KeyCode::Enter),
        165 => {
            assert!(
                out.0.join("saves/daymark-001.json").is_file(),
                "The briefing did not open a slot"
            );
        }
        205 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn playtests(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut bindings: ResMut<megacity_tactics::controls::Bindings>,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    match *frame {
        50 | 115 | 124 | 159 => keys.press(KeyCode::Enter),
        65 => keys.press(KeyCode::Digit8),
        102 => keys.press(KeyCode::KeyH),
        113 | 132 | 135 | 138 | 155 => keys.press(KeyCode::Escape),
        144 => keys.press(KeyCode::KeyB),
        162 => {
            use megacity_tactics::controls::Bind;
            bindings.rebind(Bind::One, KeyCode::KeyJ).unwrap();
            bindings.rebind(Bind::Two, KeyCode::Backspace).unwrap();
        }
        175 => keys.press(KeyCode::Digit9),
        45 | 60 | 100 | 110 | 121 | 129 | 141 | 153 | 169 | 195 => {
            capture(&mut commands, &camera, &out, *frame)
        }
        210 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn drive(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    // Give materials and fonts time to load, then use the actual map controls.
    let Some(n) = frame.checked_sub(45) else {
        return;
    };
    keys.reset_all();
    match n {
        2 => keys.press(KeyCode::KeyL),
        10..=66 if n % 8 == 2 => keys.press(KeyCode::ArrowRight),
        74 => keys.press(KeyCode::Escape),
        82 => keys.press(KeyCode::KeyI),
        // From Pax, page past the Conservancy to the last outer property.
        89 | 91 => keys.press(KeyCode::ArrowLeft),
        100 | 142 => keys.press(KeyCode::Escape),
        95 => keys.press(KeyCode::KeyM),
        102 => keys.press(KeyCode::KeyB),
        104 => keys.press(KeyCode::ArrowRight),
        106 => capture(&mut commands, &camera, &out, n),
        107 | 109 => keys.press(KeyCode::ArrowLeft),
        110 => capture(&mut commands, &camera, &out, n),
        // Advance the same restoration orders used by the ledger, without
        // depending on display scale or where the buttons were laid out.
        111 | 114 | 118 | 134 => {
            use sim::headquarters::Room::*;
            let room = match n {
                111 => {
                    keys.press(KeyCode::Escape);
                    Workshop
                }
                114 => Quarters,
                118 => Laboratory,
                _ => Containment,
            };
            // The tour has no mission income. Collect the current daily grant
            // until the next room is affordable, keeping the capture frames fixed.
            while city.campaign.funding() < room.price() {
                let before = city.campaign.funding();
                city.news = city.campaign.wait().expect("funding day");
                assert!(city.campaign.funding() > before, "tour needs grant income");
            }
            city.campaign.restore(room).expect("funded restoration");
        }
        112 | 116 | 120 | 122 | 124 | 126 | 128 | 130 | 132 | 136 | 138 => {
            city.news = city.campaign.wait().expect("construction day");
        }
        144..=168
            if n.is_multiple_of(2)
                && city
                    .campaign
                    .incident(city.campaign.districts()[0].id)
                    .is_none() =>
        {
            // Take the day directly, so the passing sky does not shift the later frames.
            city.news = city.campaign.wait().expect("a day without a mission");
        }
        // Page through the latest dispatches after a day with outside teams.
        155 => keys.press(KeyCode::KeyM),
        157 | 159 => keys.press(KeyCode::ArrowRight),
        163 => keys.press(KeyCode::Escape),
        165 => keys.press(KeyCode::KeyI),
        171 => keys.press(KeyCode::Escape),
        172 => keys.press(KeyCode::Digit1),
        0..=80 if n.is_multiple_of(8) => capture(&mut commands, &camera, &out, n),
        88 | 93 | 98 | 108 | 139 | 161 | 169 | 192 | 242 => {
            capture(&mut commands, &camera, &out, n)
        }
        260 => {
            assert_eq!(
                city.campaign.mission().map(|plan| plan.district),
                Some(city.campaign.districts()[0].id),
                "Hub deployment"
            );
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn capture(commands: &mut Commands, camera: &RenderTarget, out: &Output, n: usize) {
    commands
        .spawn(Screenshot::image(
            camera.as_image().expect("offscreen camera").clone(),
        ))
        .observe(save_to_disk(out.0.join(format!("{n:04}.png"))));
}

// Entry, first clue and interception deadline in both Caisson cases.
fn passage(
    mut sim: ResMut<megacity_tactics::battle_view::BattleSim>,
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    use sim::{
        battle::{
            Command,
            taps::{LAST, LIFT, Passage, bay},
        },
        turn::UnitId,
    };
    *frame += 1;
    keys.reset_all();
    match *frame {
        45 | 125 | 215 => capture(&mut commands, &camera, &out, *frame),
        50 => {
            for _ in 0..36 {
                let unit = UnitId(1);
                let b = sim.battle().unwrap();
                let from = b.unit(unit).unwrap().pos();
                let target = if b.third_shift().is_some() {
                    sim::battle::shift::DESK
                } else {
                    bay(LIFT)
                };
                if from == target {
                    break;
                }
                let grid = sim.state().grid();
                let path = sim::path::find_path(grid, from, target, |p| !b.grid_free(p)).unwrap();
                let cmd = Command::Move {
                    unit,
                    to: path.steps[0],
                };
                let legal = b.check(grid, cmd).is_ok();
                sim.send(if legal { cmd } else { Command::EndTurn });
            }
        }
        140 => {
            for _ in 0..45 {
                let b = sim.battle().unwrap();
                if b.two_taps()
                    .is_some_and(|t| t.passage == Passage::Walking(LAST))
                    || b.third_shift()
                        .is_some_and(|s| s.gallery(b.round_number()) == Some(LAST))
                {
                    break;
                }
                sim.send(Command::EndTurn);
            }
        }
        75 | 150 => keys.press(KeyCode::KeyO),
        245 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn morning_shift(
    mut sim: ResMut<megacity_tactics::battle_view::BattleSim>,
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    match *frame {
        50 | 90 | 130 | 170 | 210 | 250 | 415 => keys.press(KeyCode::Enter),
        45 | 85 | 125 | 165 | 205 | 245 => {
            capture(&mut commands, &camera, &out, (*frame - 45) / 40)
        }
        300 => capture(&mut commands, &camera, &out, 6),
        343 => capture(&mut commands, &camera, &out, 7),
        405 => capture(&mut commands, &camera, &out, 8),
        455 => capture(&mut commands, &camera, &out, 9),
        460 => {
            use sim::{battle::Command, civilians::CivilianId, grid::GridPos, turn::UnitId};
            let unit = UnitId(1);
            for (x, y) in [(6, 4), (7, 3)] {
                sim.send(Command::Move {
                    unit,
                    to: GridPos { x, y, z: 1 },
                });
            }
            sim.send(Command::Evacuate {
                unit,
                civilian: CivilianId(1),
            });
            assert_eq!(sim.refusal(), None);
            sim.send(Command::EndTurn);
            sim.send(Command::EndTurn);
        }
        490 | 615 => {
            use sim::{battle::Command, grid::GridPos, turn::UnitId};
            let route = if *frame == 490 {
                [(2, 6, 1), (1, 7, 1)]
            } else {
                [(1, 7, 0), (2, 7, 0)]
            };
            for (x, y, z) in route {
                sim.send(Command::Move {
                    unit: UnitId(3),
                    to: GridPos { x, y, z },
                });
                assert_eq!(sim.refusal(), None);
            }
        }
        525 | 610 | 665 => {
            for _ in 0..2 {
                sim.send(sim::battle::Command::EndTurn);
            }
        }
        650 => capture(&mut commands, &camera, &out, 10),
        750 => {
            assert!(sim.battle().unwrap().objective().search().unwrap().contact);
            capture(&mut commands, &camera, &out, 11);
        }
        770 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

// The file after the open case has no case of its own.
/// Four campaigns whose first case is in a painted place. Each opens its file.
fn cases(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    let Some(at) = frame.checked_sub(45) else {
        return;
    };
    use sim::sites::Area;
    const PLACES: [Area; 4] = [
        Area::Banking,
        Area::Control,
        Area::Reservoir,
        Area::Hospital,
    ];
    let Some(&place) = PLACES.get(at / 60) else {
        exit.write(AppExit::Success);
        return;
    };
    match at % 60 {
        0 => {
            let first = |seed| {
                let (c, _) = sim::city::Campaign::new(sim::city::prototype_districts(), seed);
                let found = c.districts().iter().any(|d| {
                    c.incident(d.id)
                        .is_some_and(|case| case.location.area() == place)
                });
                found.then_some(c)
            };
            city.campaign = (0..5000).find_map(first).expect("a case there");
        }
        3 => keys.press(KeyCode::KeyI),
        45 => capture(&mut commands, &camera, &out, *frame),
        50 => keys.press(KeyCode::Escape),
        _ => {}
    }
}

fn raid(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    city: Res<CityLayer>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    match *frame {
        45 => keys.press(KeyCode::KeyI),
        47 => keys.press(KeyCode::ArrowRight),
        53 => keys.press(KeyCode::Digit1),
        60 => keys.press(KeyCode::Enter),
        51 | 58 | 150 => capture(&mut commands, &camera, &out, *frame),
        165 => {
            let plan = city.campaign.mission().expect("raid");
            assert!(plan.context.stance.raid().is_some());
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn personnel(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    match *frame {
        45 => keys.press(KeyCode::KeyB),
        47 => keys.press(KeyCode::ArrowLeft),
        53 => keys.press(KeyCode::Escape),
        55 => {
            city.campaign.recruit().expect("day one application");
            city.campaign.recruit().expect("sixth field agent");
            city.news = city.campaign.wait().expect("next day");
            keys.press(KeyCode::Escape);
        }
        60 | 64 | 71 => keys.press(KeyCode::Digit4),
        72 => keys.press(KeyCode::Enter),
        51 | 58 | 62 | 70 | 145 => capture(&mut commands, &camera, &out, *frame),
        160 => {
            let plan = city.campaign.mission().expect("rescue");
            let contact = plan.contact.expect("named contact");
            let lineup = plan.lineup.expect("staffed rescue");
            assert_eq!(lineup.members().count(), 6);
            assert!(lineup.members().any(|s| s.id == contact.agent));
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
