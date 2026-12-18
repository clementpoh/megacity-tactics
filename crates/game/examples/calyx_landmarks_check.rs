//! Capture the Calyx overview, nine headquarters, return to the map and Hub deployment.
//! Run with `cargo run --example calyx_landmarks_check -- <directory> [width height]`.
//! The offscreen target keeps the capture size independent of display scaling.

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
    .add_plugins(BattlePlugin {
        state: prototype_state(),
        enemy_delay: std::time::Duration::from_millis(350),
    })
    .add_plugins(ResultsPlugin)
    .add_plugins(CityPlugin)
    .insert_resource(prototype_faction_names())
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f32(1. / 30.),
    ))
    .add_systems(PostStartup, setup)
    .add_systems(
        PreUpdate,
        drive
            .after(bevy::input::InputSystems)
            .before(bevy::ui::UiSystems::Focus),
    )
    .run();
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

fn drive(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    city: Res<CityLayer>,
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
        82..=106
            if n.is_multiple_of(2)
                && city
                    .campaign
                    .incident(city.campaign.districts()[0].id)
                    .is_none() =>
        {
            keys.press(KeyCode::Space)
        }
        110 => keys.press(KeyCode::Digit1),
        0..=80 if n.is_multiple_of(8) => capture(&mut commands, &camera, &out, n),
        130 | 180 => capture(&mut commands, &camera, &out, n),
        198 => {
            assert_eq!(
                city.mission.map(|plan| plan.district),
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
