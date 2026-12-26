//! Renders the equipment sheet, or the gear in a fight, to check the layout by eye:
//!   cargo run -p megacity-tactics --example loadout_scene -- <output-dir> [city|friends|friends-battle|packs|kits|daybook|range|market|restricted|helmets|battle|helmets-battle|belt|gadgets|secrets|lasting|last-secrets|inventions|drop|heal] [width height scale]

use bevy::camera::RenderTarget;
use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::{BattlePlugin, BattleSim};
use megacity_tactics::city::{CityLayer, Kit};
use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::{Civilian, CivilianId};
use sim::equipment::{Armour, Backpack, Belt, Helmet, Item, Loadout, MainWeapon, Secondary};
use sim::fog::Facing;
use sim::grid::{GridPos, PartKind, TileGrid, TileGridBuilder};
use sim::prototype_map::{prototype_map, prototype_state};
use sim::replay::SimState;
use sim::turn::UnitId;

#[derive(Resource)]
struct Out(String);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

/// Two agents with different gear facing an armed enemy in the street. The first stands at
/// `lead`.
fn scene(lead: (u16, u16)) -> SimState {
    let agent = |id, (x, y), armour, secondary| {
        Unit::with_facing(UnitId(id), Side::Squad, at(x, y), 10, 20, Facing::East).with_loadout(
            Loadout {
                main: MainWeapon::Carbine,
                secondary,
                armour,
                belt: [Belt::SteamCanister, Belt::BreachingCharge],
                backpack: Backpack::None,
                ..Loadout::default()
            },
        )
    };
    let enemy = |id, x, y| {
        Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), 8, 1, Facing::West)
            .with_weapon(sim::ranged::PISTOL)
    };
    let units = vec![
        agent(1, lead, Armour::Plate, Secondary::SuppressedPistol),
        agent(2, (8, 14), Armour::Vest, Secondary::Knife),
        enemy(11, 12, 13),
        enemy(12, 22, 1),
    ];
    SimState::mission(prototype_map(), 3, Battle::new(units), 0)
}

/// An agent beside an armed enemy who is nearly down.
fn dropped() -> SimState {
    let agent = |id, x, y, loadout| {
        Unit::with_facing(UnitId(id), Side::Squad, at(x, y), 10, 20, Facing::East)
            .with_loadout(loadout)
    };
    let units = vec![
        agent(1, 11, 13, Loadout::default()),
        agent(2, 8, 14, Loadout::default()),
        Unit::with_facing(UnitId(11), Side::Enemy, at(12, 13), 4, 1, Facing::West)
            .with_weapon(sim::ranged::MARKSMAN_RIFLE),
        Unit::with_facing(UnitId(12), Side::Enemy, at(22, 1), 8, 1, Facing::West),
    ];
    SimState::mission(prototype_map(), 3, Battle::new(units).with_salvage(), 0)
}

/// A medic beside a hurt agent with a jammer, and a camera beside them both.
fn hurt() -> SimState {
    let agent = |id, x, initiative, backpack| {
        Unit::with_facing(
            UnitId(id),
            Side::Squad,
            at(x, 13),
            10,
            initiative,
            Facing::All,
        )
        .with_loadout(Loadout {
            backpack,
            armour: Armour::None,
            ..Loadout::default()
        })
    };
    let units = vec![
        agent(1, 11, 20, Backpack::MedicalPack),
        agent(2, 12, 10, Backpack::Jammer),
        Unit::with_facing(UnitId(11), Side::Enemy, at(13, 13), 8, 30, Facing::West),
    ];
    let crew = vec![Civilian::press(CivilianId(1000), at(9, 13))];
    SimState::mission(prototype_map(), 3, Battle::with_civilians(units, crew), 0)
}

/// An agent with a shotgun, a loudhailer and two canisters, a target close by, and people.
fn gadgets() -> SimState {
    let kit = Loadout {
        main: MainWeapon::Shotgun,
        secondary: Secondary::Loudhailer,
        armour: Armour::WatchersCoat,
        belt: [Belt::FlashCanister, Belt::Tonic],
        backpack: Backpack::None,
        ..Loadout::default()
    };
    let units = vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(8, 13), 10, 20, Facing::East)
            .with_loadout(kit),
        Unit::with_facing(UnitId(2), Side::Squad, at(8, 14), 10, 15, Facing::East),
        Unit::with_facing(UnitId(11), Side::Enemy, at(10, 13), 12, 5, Facing::West)
            .with_weapon(sim::ranged::PISTOL),
        Unit::with_facing(UnitId(12), Side::Enemy, at(14, 14), 8, 4, Facing::West),
    ];
    let person = |id, x, y| {
        let public = sim::civilians::Affiliation::Public;
        Civilian::new(CivilianId(id), at(x, y), public)
    };
    let people = vec![person(1, 11, 14), person(2, 7, 12)];
    let battle = Battle::with_civilians(units, people);
    SimState::mission(prototype_map(), 3, battle, 0)
}

/// The doorway closest to the middle of the street scene, and a free tile on this side.
fn doorway() -> (GridPos, GridPos) {
    let map = prototype_map();
    let from = at(10, 13);
    let far = |p: GridPos| p.x.abs_diff(from.x) + p.y.abs_diff(from.y);
    let cells = (0..24).flat_map(|x| (0..24).map(move |y| at(x, y)));
    let door = cells
        .filter(|&p| map.is_doorway(p) && sim::path::is_standable(&map, p))
        .min_by_key(|&p| far(p))
        .expect("a doorway");
    let beside = sim::grid::neighbours_on_level(door)
        .filter(|&p| sim::path::is_standable(&map, p))
        .min_by_key(|&p| far(p))
        .expect("a way in");
    (door, beside)
}

/// An agent with a drone, chalk and a gas canister beside a doorway, and one with a dart gun.
fn friends() -> SimState {
    let (_, lead) = doorway();
    let kit = |secondary, belt, backpack| Loadout {
        main: MainWeapon::Carbine,
        secondary,
        armour: Armour::Vest,
        belt,
        backpack,
        ..Loadout::default()
    };
    let units = vec![
        Unit::with_facing(UnitId(1), Side::Squad, lead, 10, 20, Facing::All).with_loadout(kit(
            Secondary::SedativePistol,
            [Belt::GasCanister, Belt::WardingChalk],
            Backpack::SpotterDrone,
        )),
        Unit::with_facing(UnitId(11), Side::Enemy, at(12, 13), 12, 5, Facing::West)
            .with_weapon(sim::ranged::PISTOL),
        Unit::with_facing(UnitId(12), Side::Enemy, at(22, 1), 8, 4, Facing::West),
    ];
    let public = sim::civilians::Affiliation::Public;
    let people = vec![Civilian::new(CivilianId(1), at(10, 14), public)];
    let battle = Battle::with_civilians(units, people);
    SimState::mission(prototype_map(), 3, battle, 0)
}

/// One agent in each helmet, an enemy close by to hide in steam and people out of sight.
fn helmets() -> SimState {
    let agent = |id, (x, y), initiative, helmet| {
        Unit::with_facing(
            UnitId(id),
            Side::Squad,
            at(x, y),
            10,
            initiative,
            Facing::East,
        )
        .with_loadout(Loadout {
            helmet,
            ..Loadout::default()
        })
    };
    let units = vec![
        agent(1, (8, 13), 20, Helmet::ListeningHeadset),
        agent(2, (8, 14), 19, Helmet::ThermalVisor),
        agent(3, (7, 12), 18, Helmet::TunnelHelmet),
        agent(4, (9, 12), 17, Helmet::RangeVisor),
        agent(5, (7, 14), 16, Helmet::FlashVisor),
        agent(6, (6, 13), 15, Helmet::Standard).with_loadout(Loadout {
            secondary: Secondary::Loudhailer,
            ..Loadout::default()
        }),
        Unit::with_facing(UnitId(11), Side::Enemy, at(11, 14), 12, 5, Facing::East),
    ];
    let public = sim::civilians::Affiliation::Public;
    let people = vec![
        Civilian::new(CivilianId(1), at(9, 10), public),
        Civilian::new(CivilianId(2), at(10, 9), public),
    ];
    let battle = Battle::with_civilians(units, people);
    SimState::mission(prototype_map(), 3, battle, 0)
}

/// One agent for each secret: in a crowd, beside the water main, and at the pump station wall.
fn secrets() -> SimState {
    let agent = |id, (x, y), initiative, item| {
        Unit::with_facing(
            UnitId(id),
            Side::Squad,
            at(x, y),
            10,
            initiative,
            Facing::All,
        )
        .with_loadout(Loadout {
            belt: [item, Belt::None],
            ..Loadout::default()
        })
    };
    let enemy = |id, x, y| {
        Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), 12, 1, Facing::West)
            .with_weapon(sim::ranged::PISTOL)
    };
    let units = vec![
        agent(1, (15, 13), 30, Belt::CrowdStunner),
        agent(2, (11, 12), 20, Belt::MainsKey),
        agent(3, (16, 18), 10, Belt::KeystoneCharge),
        enemy(11, 17, 13),
        enemy(12, 16, 14),
        enemy(13, 18, 18),
    ];
    let public = sim::civilians::Affiliation::Public;
    let people = vec![Civilian::new(CivilianId(1), at(16, 12), public)];
    let battle = Battle::with_civilians(units, people);
    SimState::mission(prototype_map(), 3, battle, 0)
}

/// Two rooms with a door between them, for the secrets that last.
fn rooms() -> TileGrid {
    let part = |kind| sim::grid::MapPart {
        kind,
        material: sim::grid::Material::Concrete,
        owner: Some(sim::sites::RESERVE),
        value: 5,
        hp: 20,
        embedded: None,
    };
    let mut map = TileGridBuilder::new(20, 14, 1);
    for x in 0..20 {
        for y in 0..14 {
            map.place(at(x, y), part(PartKind::Floor));
        }
    }
    for y in 0..14 {
        map.place(at(9, y), part(PartKind::Wall));
    }
    for x in 10..20 {
        map.place(at(x, 4), part(PartKind::Wall));
    }
    map.device(DOOR, sim::grid::Device::Door);
    map.exit(at(0, 0));
    map.build()
}

const DOOR: GridPos = GridPos { x: 9, y: 7, z: 0 };

/// An agent each for the seal, the lamp, the stand-in and the litany.
fn lasting() -> SimState {
    let agent = |id: u16, (x, y), item| {
        let initiative = 40 - id as u8;
        Unit::with_facing(
            UnitId(id),
            Side::Squad,
            at(x, y),
            10,
            initiative,
            Facing::East,
        )
        .with_loadout(Loadout {
            belt: [item, Belt::None],
            ..Loadout::default()
        })
    };
    let units = vec![
        agent(1, (5, 7), Belt::MasterSeal),
        agent(2, (4, 10), Belt::DaylightLamp),
        agent(3, (2, 3), Belt::StandInProjector),
        agent(4, (4, 8), Belt::Litany),
        Unit::with_facing(UnitId(11), Side::Enemy, at(10, 11), 12, 1, Facing::West)
            .with_weapon(sim::ranged::PISTOL),
        Unit::with_facing(UnitId(12), Side::Enemy, at(8, 1), 12, 2, Facing::West)
            .with_weapon(sim::ranged::PISTOL),
        Unit::with_facing(
            UnitId(13),
            Side::Enemy,
            at(7, 5),
            sim::battle::HUSK_HP,
            3,
            Facing::West,
        )
        .with_kind(sim::battle::UnitKind::Husk(sim::battle::HuskState::Living)),
    ];
    SimState::mission(rooms(), 3, Battle::new(units), 0)
}

/// The Bureau's own inventions, a Borer in the next room and a shell on its way.
fn inventions() -> SimState {
    use sim::battle::{HuskState, UnitKind};
    use sim::projects::Project;
    let briefing = sim::projects::Briefing::of([Project::GutStone, Project::HuskTissue]);
    let agent = |id: u16, (x, y), belt, backpack| {
        let initiative = 40 - id as u8;
        Unit::with_facing(
            UnitId(id),
            Side::Squad,
            at(x, y),
            10,
            initiative,
            Facing::East,
        )
        .with_loadout(Loadout {
            belt: [belt, Belt::None],
            backpack,
            ..Loadout::default()
        })
        .with_briefing(briefing)
    };
    let horror = |id, (x, y), hp, kind| {
        Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), hp, 1, Facing::All).with_kind(kind)
    };
    let units = vec![
        agent(1, (8, 9), Belt::None, Backpack::CuttingRig),
        agent(2, (4, 8), Belt::None, Backpack::FlightHarness),
        agent(3, (8, 2), Belt::HomeCharge, Backpack::None),
        agent(4, (3, 11), Belt::LastStand, Backpack::None),
        horror(11, (14, 9), sim::battle::BORER_HP, UnitKind::Borer),
        horror(12, (7, 12), 1, UnitKind::Husk(HuskState::Shell)),
    ];
    SimState::mission(rooms(), 3, Battle::new(units), 0)
}

/// A Garrison rifle on the near side of a wall from its target, and a Vatborn on loan.
fn last_secrets() -> SimState {
    let agent = |id: u16, (x, y), main| {
        let initiative = 40 - id as u8;
        let post = at(x, y);
        Unit::with_facing(UnitId(id), Side::Squad, post, 10, initiative, Facing::East).with_loadout(
            Loadout {
                main,
                ..Loadout::default()
            },
        )
    };
    let gunman = |id, (x, y), facing| {
        Unit::with_facing(UnitId(id), Side::Enemy, at(x, y), 12, 1, facing)
            .with_weapon(sim::ranged::PISTOL)
    };
    let amarant = Side::Faction(sim::prototype_map::BIOTECH_HOUSE);
    let units = vec![
        agent(1, (6, 10), MainWeapon::GarrisonRifle),
        agent(2, (11, 12), MainWeapon::Carbine),
        gunman(11, (12, 10), Facing::West),
        gunman(12, (8, 12), Facing::West),
        Unit::with_facing(
            UnitId(97),
            amarant,
            at(6, 12),
            sim::battle::VATBORN_HP,
            5,
            Facing::East,
        )
        .with_kind(sim::battle::UnitKind::Vatborn),
    ];
    let person = Civilian::new(
        CivilianId(1),
        at(14, 10),
        sim::civilians::Affiliation::Public,
    );
    let battle = Battle::with_civilians(units, vec![person]);
    SimState::mission(rooms(), 3, battle, 0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let mode = args.next().unwrap_or_else(|| "city".into());
    let city = matches!(
        mode.as_str(),
        "city"
            | "friends"
            | "packs"
            | "kits"
            | "daybook"
            | "range"
            | "market"
            | "restricted"
            | "helmets"
    );
    let size: Vec<f32> = args.filter_map(|a| a.parse().ok()).collect();
    let [width, height, scale] = size.try_into().unwrap_or([1280., 720., 1.]);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new((width * scale) as u32, (height * scale) as u32)
                    .with_scale_factor_override(scale),
                ..default()
            }),
            ..default()
        }),
    )
    .add_plugins(MapViewPlugin {
        grid: if matches!(mode.as_str(), "lasting" | "last-secrets" | "inventions") {
            rooms()
        } else {
            prototype_map()
        },
        focus: if matches!(mode.as_str(), "lasting" | "last-secrets" | "inventions") {
            (7.0, 7.0)
        } else {
            (10.0, 13.0)
        },
    })
    .add_plugins(BattlePlugin {
        state: match mode.as_str() {
            "city" | "friends" | "packs" | "kits" | "daybook" | "range" | "market"
            | "restricted" | "helmets" => prototype_state(),
            "gadgets" => gadgets(),
            "friends-battle" => friends(),
            "heal" => hurt(),
            "helmets-battle" => helmets(),
            "secrets" => secrets(),
            "lasting" => lasting(),
            "inventions" => inventions(),
            "last-secrets" => last_secrets(),
            "belt" => scene((10, 12)),
            "drop" => dropped(),
            _ => scene((8, 13)),
        },
        enemy_delay: std::time::Duration::from_millis(100),
    })
    .insert_resource(Out(out))
    .add_systems(PostStartup, off_screen);
    if city {
        let save = std::env::temp_dir().join(format!("loadout-scene-{}.json", std::process::id()));
        app.add_plugins(megacity_tactics::results::ResultsPlugin)
            .add_plugins(megacity_tactics::city::CityPlugin);
        megacity_tactics::saves::install(&mut app, save).expect("a new campaign");
        if mode == "daybook" {
            app.add_systems(
                PreUpdate,
                drive_daybook
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "friends" {
            app.add_systems(
                PreUpdate,
                drive_friends
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "kits" {
            app.add_systems(
                PreUpdate,
                drive_kits
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "helmets" {
            app.add_systems(
                PreUpdate,
                drive_helmets
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "market" {
            app.add_systems(
                PreUpdate,
                drive_market
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "restricted" {
            app.add_systems(
                PreUpdate,
                drive_restricted
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "packs" {
            app.add_systems(
                PreUpdate,
                drive_packs
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else if mode == "range" {
            app.add_systems(
                PreUpdate,
                drive_range
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        } else {
            app.add_systems(
                PreUpdate,
                drive_city
                    .after(bevy::input::InputSystems)
                    .before(bevy::ui::UiSystems::Focus),
            );
        }
    } else if mode == "heal" {
        app.add_systems(
            PreUpdate,
            drive_heal
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "helmets-battle" {
        app.add_systems(
            PreUpdate,
            drive_helmets_battle
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "drop" {
        app.add_systems(
            PreUpdate,
            drive_drop
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "friends-battle" {
        app.add_systems(
            PreUpdate,
            drive_friends_battle
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "gadgets" {
        app.add_systems(
            PreUpdate,
            drive_gadgets
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "lasting" || mode == "inventions" {
        app.insert_resource(if mode == "lasting" {
            Script::lasting()
        } else {
            Script::inventions()
        });
        app.add_systems(
            PreUpdate,
            drive_script
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "last-secrets" {
        app.add_systems(
            PreUpdate,
            drive_last_secrets
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "secrets" {
        app.add_systems(
            PreUpdate,
            drive_secrets
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else if mode == "belt" {
        app.add_systems(
            PreUpdate,
            drive_belt
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    } else {
        app.add_systems(
            PreUpdate,
            drive_battle
                .after(bevy::input::InputSystems)
                .before(bevy::ui::UiSystems::Focus),
        );
    }
    app.run();
}

/// Draw to an image, so the pictures come out even while the screen is locked.
fn off_screen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
    window: Single<&Window>,
) {
    let size = window.physical_size();
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.insert_resource(Canvas(handle.clone()));
    commands
        .entity(*camera)
        .insert((RenderTarget::Image(handle.into()), IsDefaultUiCamera));
}

#[derive(Resource)]
struct Canvas(Handle<Image>);

/// Press one key every few frames, then take a picture where a step asks for one.
fn play(
    frame: u32,
    steps: &[(KeyCode, Option<&str>)],
    keys: &mut ButtonInput<KeyCode>,
    commands: &mut Commands,
    (canvas, out): (&Handle<Image>, &str),
) -> bool {
    const START: u32 = 60;
    const STEP: u32 = 16;
    let Some(since) = frame.checked_sub(START) else {
        return false;
    };
    let Some(&(key, name)) = steps.get((since / STEP) as usize) else {
        return true;
    };
    match since % STEP {
        0 => keys.press(key),
        1 => keys.release(key),
        12 => {
            if let Some(name) = name {
                commands
                    .spawn(Screenshot::image(canvas.clone()))
                    .observe(save_to_disk(format!("{out}/{name}.png")));
            }
        }
        _ => {}
    }
    false
}

fn drive_city(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let steps = [
        (KeyB, None),
        // Back from the roster opens the applicant's file. Forward again is the first agent.
        (ArrowLeft, None),
        (ArrowRight, Some("1-file")),
        (KeyE, Some("2-standard-issue")),
        (Enter, None),
        (ArrowRight, Some("3-compare")),
        (Enter, None),
        (Escape, None),
        (ArrowDown, None),
        (Enter, Some("4-secondary")),
        (ArrowRight, Some("4-baton")),
        (Escape, None),
        (ArrowDown, None),
        (Enter, None),
        (ArrowRight, None),
        (Enter, None),
        (Escape, Some("5-chosen")),
        (ArrowRight, None),
        (Enter, None),
        (ArrowRight, None),
        (Enter, Some("6-none-left")),
        (Escape, None),
        (ArrowDown, None),
        (ArrowDown, None),
        (Enter, Some("7-belt-empty")),
        (ArrowRight, None),
        (ArrowRight, Some("8-charge")),
        (KeyP, None),
        (Enter, Some("9-bought")),
        (Escape, Some("10-belts")),
        // Back to the charge, and buy until the money runs out.
        (Enter, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, None),
        (KeyP, Some("11-no-funds")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// The helmet cards, and the agent in three of them.
fn drive_helmets(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, None),
        (KeyE, None),
        (ArrowDown, None),
        (ArrowDown, Some("helmets-1-slot")),
        (Enter, None),
        (ArrowRight, Some("helmets-2-range")),
        (KeyP, None),
        (Enter, Some("helmets-3-worn")),
        (ArrowRight, None),
        (KeyP, None),
        (Enter, Some("helmets-4-tunnel")),
        (ArrowDown, Some("helmets-5-headset")),
        (ArrowRight, Some("helmets-6-thermal")),
        (Escape, None),
        (ArrowDown, None),
        (ArrowDown, None),
        (Enter, Some("helmets-7-belt")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Each helmet's view, somebody in steam and the footsteps of people out of sight.
fn drive_helmets_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    if *frame == 60 + 16 + 8 {
        sim.send(Command::Throw {
            unit: UnitId(2),
            at: at(11, 14),
        });
    }
    // The people behind the pipes leave when they are told to.
    if *frame == 60 + 16 * 10 + 8 {
        sim.send(Command::Hail { unit: UnitId(6) });
    }
    let steps = [
        (F24, Some("fight-1-headset")),
        (Space, None),
        (F24, None),
        (F24, Some("fight-2-thermal")),
        (Space, None),
        (F24, Some("fight-3-tunnel")),
        (Space, None),
        (F24, Some("fight-4-range")),
        (Space, None),
        (F24, Some("fight-5-flash")),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("fight-6-footsteps")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// A rifle that its maker will not sell, so the Ferrymen offer one.
fn drive_market(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<megacity_tactics::city::CityLayer>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    if *frame == 40 {
        let c = &mut city.campaign;
        let ids: Vec<_> = c.districts().iter().map(|d| d.id).collect();
        let open = ids.into_iter().find(|&d| c.incident(d).is_some());
        let plan = c.launch(open.expect("a case")).expect("a mission");
        let mut report = sim::results::mission_report(&plan.start(), plan.context);
        report.outcome = Some(sim::battle::Outcome::EnemyWon);
        report.standing.faction = sim::sites::RESERVE;
        report.standing.from_collateral = -40;
        let squad = plan.lineup.into_iter().flat_map(|l| l.members());
        report.soldiers = squad
            .map(|agent| sim::soldiers::Service::returned(agent, 0, false))
            .collect();
        c.debrief(&report).expect("a filed report");
    }
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, None),
        (KeyE, None),
        (Enter, None),
        (ArrowRight, Some("market-1-refused")),
        (KeyP, Some("market-2-bought")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// The Ferrymen's one restricted item in a week when it is the sealed suit: the notice, the
/// card and the purchase.
fn drive_restricted(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<megacity_tactics::city::CityLayer>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    if *frame == 40 {
        let c = &mut city.campaign;
        let suit = sim::equipment::Item::Armour(sim::equipment::Armour::SealedSuit);
        c.preserve_escape_from(10_000);
        while c.restricted_goods() != Some(suit) || c.can_smuggle(suit).is_err() {
            c.wait().expect("a quiet day");
        }
    }
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, Some("restricted-1-notice")),
        (KeyE, None),
        (ArrowDown, None),
        (ArrowDown, None),
        (ArrowDown, Some("restricted-2-belt")),
        (ArrowUp, None),
        (Enter, None),
        (ArrowRight, None),
        (ArrowRight, Some("restricted-3-offer")),
        (KeyP, Some("restricted-4-bought")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Which key goes down at each step and what to call the picture after it, then when to open a
/// menu and where. F24 does nothing. It waits, or keeps the pointer still for a picture.
#[derive(Resource)]
struct Script {
    steps: Vec<(KeyCode, Option<&'static str>)>,
    menus: Vec<(u32, GridPos)>,
}

impl Script {
    fn lasting() -> Self {
        use KeyCode::*;
        let steps = vec![
            (KeyY, None),
            (F24, None),
            (F24, None),
            (F24, None),
            (F24, None),
            (ArrowDown, Some("1-seal")),
            (Enter, None),
            (F24, Some("2-sealed")),
            (Space, None),
            (F24, None),
            (ArrowUp, Some("3-lamp")),
            (Enter, None),
            (F24, Some("4-lit")),
            (Space, None),
            (F24, None),
            (ArrowUp, Some("5-project")),
            (Enter, None),
            (F24, Some("6-projected")),
            (Space, None),
            (F24, None),
            (ArrowUp, Some("7-litany")),
            (Enter, None),
            (F24, Some("8-playing")),
            (Space, None),
            (F24, None),
            (F24, None),
            (F24, Some("9-afterwards")),
            (KeyL, Some("10-log")),
        ];
        let menus = vec![(4, DOOR), (9, at(8, 10)), (14, at(6, 3)), (19, at(4, 8))];
        Self { steps, menus }
    }

    fn inventions() -> Self {
        use KeyCode::*;
        let steps = vec![
            (KeyY, None),
            (F24, None),
            (F24, Some("1-marked")),
            (F24, None),
            (F24, None),
            (ArrowUp, Some("2-cut")),
            (Enter, None),
            (F24, Some("3-cut-through")),
            (Space, None),
            (F24, None),
            (ArrowUp, Some("4-leap")),
            (Enter, None),
            (F24, Some("5-landed")),
            (Space, None),
            (F24, None),
            (ArrowUp, Some("6-charge")),
            (Enter, None),
            (F24, Some("7-placed")),
            (Space, None),
            (F24, None),
            (F24, None),
            (F24, None),
            (F24, None),
            (F24, Some("8-afterwards")),
            (KeyL, Some("9-log")),
        ];
        let menus = vec![(4, at(9, 9)), (9, at(3, 5)), (14, at(9, 2))];
        Self { steps, menus }
    }
}

/// Open a menu for each order in the script, choose it, and see what the enemies make of it.
#[allow(clippy::too_many_arguments)]
fn drive_script(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (sim, script): (Res<BattleSim>, Res<Script>),
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    let Script { steps, menus } = &*script;
    let step = frame.saturating_sub(60) / 16;
    let &(_, target) = menus
        .iter()
        .rev()
        .find(|(from, _)| step + 1 >= *from)
        .unwrap_or(&menus[0]);
    // On the floor itself: a point above it would be over the tile behind.
    let point = sim.storey().centre(target).with_y(sim.storey().floor(0));
    let opened = |from| (60 + 16 * from + 5..60 + 16 * (from + 3)).contains(&*frame);
    // Leave an open menu alone, or the pointer would choose for the keys.
    window.set_cursor_position(if menus.iter().any(|&(from, _)| opened(from)) {
        Some(Vec2::new(20., 400.))
    } else {
        camera.world_to_viewport(eye, point).ok()
    });
    mouse.reset_all();
    if menus.iter().any(|(from, _)| *frame == 60 + 16 * from + 4) {
        mouse.press(MouseButton::Right);
    }
    if play(*frame, steps, &mut keys, &mut commands, (&canvas.0, &out.0)) {
        exit.write(AppExit::Success);
    }
}

/// Fire the Garrison rifle through a wall, then watch the Vatborn on loan take its turns.
fn drive_last_secrets(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let steps = [
        (F24, None),
        (Tab, None),
        (F24, Some("1-through-the-wall")),
        (Enter, None),
        (F24, None),
        (F24, Some("2-fired")),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, Some("3-vatborn")),
        (F24, None),
        (F24, None),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("4-vatborn-fights")),
        (KeyL, Some("5-log")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

fn drive_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut sim: ResMut<BattleSim>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    if *frame == 50 && sim.battle().is_some_and(|b| b.active() != Some(UnitId(1))) {
        sim.send(Command::EndTurn);
    }
    let steps = [
        (Tab, Some("1-targets")),
        (Digit4, Some("2-sidearm")),
        (Enter, None),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("3-after-fire")),
        (KeyL, Some("4-log")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Throw a canister, then set a charge on the gas line and wait for it.
#[allow(clippy::too_many_arguments)]
fn drive_belt(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    if *frame == 50 && sim.battle().is_some_and(|b| b.active() != Some(UnitId(1))) {
        sim.send(Command::EndTurn);
    }
    // F24 does nothing. It waits, or keeps the pointer still for a picture.
    let steps = [
        (F24, None),
        (F24, Some("1-throw-menu")),
        (ArrowDown, None),
        (F24, Some("2-throw")),
        (Enter, None),
        (F24, Some("3-steam")),
        (F24, None),
        (F24, Some("4-charge-menu")),
        (ArrowUp, Some("5-charge")),
        (Enter, None),
        (F24, Some("6-placed")),
        (Space, None),
        (Space, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (Space, None),
        (F24, Some("7-went-off")),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("8-after")),
    ];
    let step = frame.saturating_sub(60) / 16;
    let target = if step < 6 { at(14, 12) } else { at(10, 11) };
    let point = sim.storey().centre(target);
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 65 || *frame == 60 + 16 * 6 + 5 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// The items that every faction sells: their cards in each slot, bought and worn.
fn drive_range(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, None),
        (KeyE, None),
        (Enter, None),
        (ArrowDown, Some("1-shotgun")),
        (KeyP, None),
        (Enter, None),
        (Escape, None),
        (ArrowDown, None),
        (Enter, None),
        (ArrowDown, Some("2-hammer")),
        (ArrowRight, Some("3-loudhailer")),
        (Escape, None),
        (ArrowDown, None),
        (Enter, None),
        (ArrowDown, None),
        (KeyP, Some("4-coat")),
        (Enter, None),
        (Escape, None),
        (ArrowDown, None),
        (Enter, None),
        (ArrowDown, None),
        (ArrowRight, Some("5-belt")),
        (ArrowDown, None),
        (ArrowRight, Some("6-belt-end")),
        (Escape, Some("7-worn")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// The menus and forecasts for the items that an agent uses in the field.
#[allow(clippy::too_many_arguments)]
fn drive_friends_battle(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    let (door, lead) = doorway();
    let unit = UnitId(1);
    // Fly to the nearest tile the drone can reach that the gunman sees.
    if *frame == 180 {
        let grid = sim.state().grid();
        let reach = sim.battle().unwrap().drone_reach(grid, unit);
        let far = |p: &GridPos| p.x.abs_diff(lead.x) + p.y.abs_diff(lead.y);
        let gunman = sim.battle().unwrap().unit(UnitId(11)).unwrap();
        let seen = |p: &GridPos| sim::ranged::sight(grid, gunman, *p).is_ok();
        let to = reach.into_iter().filter(seen).min_by_key(far).unwrap();
        sim.send(Command::Fly { unit, to });
    } else if *frame == 181 {
        sim.send(Command::Chalk { unit, at: door });
    } else if *frame == 214 {
        sim.send(Command::EndTurn);
        sim.send(Command::ShootDrone {
            unit: UnitId(11),
            owner: unit,
        });
    }
    let steps = [
        (KeyY, None),
        (F24, None),
        (F24, None),
        (F24, Some("1-door-menu")),
        (ArrowUp, Some("2-last-order")),
        (ArrowUp, Some("3-order-above")),
        (Escape, None),
        (F24, None),
        (F24, Some("4-drone-and-chalk")),
        (F24, Some("5-drone-shot")),
        (F24, Some("6-drone-after")),
    ];
    let point = sim.storey().centre(door);
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 112 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Each secret's order in the menu, and what it did.
#[allow(clippy::too_many_arguments)]
fn drive_secrets(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    // F24 does nothing. It waits, or keeps the pointer still for a picture.
    let steps = [
        (KeyY, None),
        (F24, None),
        (F24, None),
        (F24, Some("1-stun-menu")),
        (ArrowUp, Some("2-stun")),
        (Enter, None),
        (F24, Some("3-stunned")),
        (Space, None),
        (F24, None),
        (F24, Some("4-key-menu")),
        (ArrowUp, None),
        (ArrowUp, Some("5-flood")),
        (Enter, None),
        (F24, Some("6-flooded")),
        (Space, None),
        (F24, None),
        (F24, Some("7-keystone-menu")),
        (ArrowUp, Some("8-keystone")),
        (Enter, None),
        (Enter, None),
        (F24, Some("9-placed")),
        (F24, None),
    ];
    // When to open a menu, and where.
    let menus = [
        (3, at(15, 13)),
        (9, sim::prototype_map::WATER_MAIN_AT),
        (16, at(17, 18)),
    ];
    let step = frame.saturating_sub(60) / 16;
    let (_, target) = menus
        .into_iter()
        .rev()
        .find(|(from, _)| step + 1 >= *from)
        .unwrap_or(menus[0]);
    let point = sim.storey().centre(target);
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if menus.iter().any(|(from, _)| *frame == 60 + 16 * from + 4) {
        mouse.press(MouseButton::Right);
    }
    // The wall gives way at the start of the agent's next turn.
    if *frame == 60 + 16 * 21 + 2 {
        while sim
            .battle()
            .is_some_and(|b| b.round_number() < 2 || b.active() != Some(UnitId(3)))
        {
            sim.send(Command::EndTurn);
        }
    }
    if *frame == 60 + 16 * 22 + 40 {
        commands
            .spawn(Screenshot::image(canvas.0.clone()))
            .observe(save_to_disk(format!("{}/10-dropped.png", out.0)));
    }
    let done = play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    );
    if done && *frame > 60 + 16 * 22 + 50 {
        exit.write(AppExit::Success);
    }
}

/// The items for friends, after two clean missions for the Founders' Reserve and the Senate.
fn drive_friends(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<megacity_tactics::city::CityLayer>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    if *frame == 1 {
        for faction in [sim::sites::RESERVE, sim::sites::SENATE] {
            let c = &mut city.campaign;
            let mut open = c.districts().iter().map(|d| d.id);
            let district = open.find(|&d| c.incident(d).is_some()).unwrap();
            let plan = c.launch(district).unwrap();
            let mut report = sim::results::mission_report(&plan.start(), plan.context);
            report.outcome = Some(sim::battle::Outcome::SquadWon);
            report.standing.faction = faction;
            report.standing.from_outcome = 10;
            let squad = plan.lineup.into_iter().flat_map(|l| l.members());
            report.soldiers = squad
                .map(|agent| sim::soldiers::Service::returned(agent, 0, false))
                .collect();
            c.debrief(&report).unwrap();
        }
    }
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, None),
        (KeyE, None),
        (Enter, None),
        (ArrowDown, None),
        (ArrowRight, Some("1-heavy-gun")),
        (KeyP, None),
        (Enter, None),
        (Escape, Some("2-worn")),
        (ArrowDown, None),
        (Enter, None),
        (ArrowDown, None),
        (ArrowDown, Some("3-shield")),
        (Escape, None),
        (ArrowDown, None),
        (ArrowDown, None),
        (Enter, None),
        (ArrowDown, None),
        (ArrowRight, None),
        (ArrowRight, None),
        (ArrowRight, None),
        (ArrowRight, Some("4-gag-order")),
        (ArrowDown, Some("5-belt")),
        (Escape, None),
        (ArrowDown, Some("6-belt-two")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

type Eyes<'w, 's> = Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<Camera3d>>;

fn drive_gadgets(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    (mut keys, mut mouse): (
        ResMut<ButtonInput<KeyCode>>,
        ResMut<ButtonInput<MouseButton>>,
    ),
    mut sim: ResMut<BattleSim>,
    (mut windows, cameras): (Query<&mut Window>, Eyes),
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    let order = match *frame {
        50 => None,
        // Halfway through the steps below.
        142 => Some(Command::Toss {
            unit: UnitId(1),
            at: at(11, 13),
            item: Belt::FlashCanister,
        }),
        143 => Some(Command::Dose { unit: UnitId(1) }),
        _ => None,
    };
    if let Some(order) = order {
        sim.send(order);
    }
    let steps = [
        (F24, None),
        (F24, Some("1-own-menu")),
        (ArrowUp, Some("2-tonic")),
        (ArrowUp, Some("3-loudhailer")),
        (Escape, None),
        (F24, None),
        (F24, Some("4-used")),
        (F24, Some("5-after")),
        (Tab, Some("6-shotgun")),
    ];
    let point = sim.storey().centre(at(8, 13));
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 65 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// The Daybook's pages about equipment, from the end of the kit back to the carbine.
fn drive_daybook(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    // The map flies in first, in real time.
    if time.elapsed_secs() < 8. {
        return;
    }
    *frame += 1;
    // Headquarters, its last room, and the book on the desk there.
    let mut steps = vec![
        (KeyB, None),
        (Enter, None),
        (ArrowLeft, Some("0-desk")),
        (Enter, Some("0-open")),
    ];
    const PAGES: [&str; 42] = [
        "p01", "p02", "p03", "p04", "p05", "p06", "p07", "p08", "p09", "p10", "p11", "p12", "p13",
        "p14", "p15", "p16", "p17", "p18", "p19", "p20", "p21", "p22", "p23", "p24", "p25", "p26",
        "p27", "p28", "p29", "p30", "p31", "p32", "p33", "p34", "p35", "p36", "p37", "p38", "p39",
        "p40", "p41", "p42",
    ];
    steps.extend(PAGES.map(|page| (ArrowLeft, Some(page))));
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Six saved kits, one that is short of gear, and the name field.
#[allow(clippy::too_many_arguments)]
fn drive_kits(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    mut typed: MessageWriter<KeyboardInput>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    // The map flies in first, in real time.
    if time.elapsed_secs() < 8. {
        return;
    }
    *frame += 1;
    if *frame == 20 {
        let plain = Loadout::default();
        let medic = Loadout {
            armour: Armour::Plate,
            backpack: Backpack::MedicalPack,
            belt: [Belt::FieldStim, Belt::BreachingCharge],
            ..plain
        };
        let quiet = Loadout {
            main: MainWeapon::MarksmanRifle,
            secondary: Secondary::SuppressedPistol,
            backpack: Backpack::Jammer,
            ..plain
        };
        let names = [
            "Breach medic",
            "Quiet watch",
            "Standard",
            "Camera shy",
            "Door",
            "Wwwwwwwwwwwwwwwwww",
        ];
        city.kits = names
            .into_iter()
            .zip([medic, quiet, plain, quiet, medic, medic])
            .map(|(name, loadout)| Kit {
                name: name.into(),
                loadout,
            })
            .collect();
        // Someone else has the plate.
        let other = city.campaign.roster().members()[3].soldier.id;
        let _ = city.campaign.equip(other, Item::Armour(Armour::Plate));
    }
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, None),
        (KeyE, Some("1-sheet")),
        (KeyK, None),
        (ArrowUp, None),
        (ArrowUp, Some("2-kits")),
        (Enter, Some("3-given")),
        (ArrowDown, Some("4-second")),
        (KeyX, Some("5-delete")),
        (ArrowUp, None),
        (ArrowUp, Some("6-save")),
        (Enter, None),
        (F24, Some("7-name")),
    ];
    if *frame == 60 + 16 * 13 {
        for letter in ["d", "o", "o", "r"] {
            typed.write(KeyboardInput {
                key_code: KeyD,
                logical_key: Key::Character(letter.into()),
                state: ButtonState::Pressed,
                text: Some(letter.into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
        }
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// The backpack slot and its two cards.
fn drive_packs(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let steps = [
        (KeyB, None),
        (ArrowLeft, None),
        (ArrowRight, None),
        (KeyE, None),
        (ArrowUp, Some("1-slot")),
        (Enter, Some("2-empty")),
        (ArrowRight, Some("3-medical")),
        (ArrowRight, Some("4-jammer")),
        (KeyP, None),
        (Enter, Some("5-equipped")),
        (Escape, Some("6-worn")),
    ];
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Knock the enemy down for good, then swap guns with what they dropped.
#[allow(clippy::too_many_arguments)]
fn drive_drop(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    if *frame == 50 {
        if sim.battle().is_some_and(|b| b.active() != Some(UnitId(1))) {
            sim.send(Command::EndTurn);
        }
        sim.send(Command::Attack {
            unit: UnitId(1),
            target: UnitId(11),
        });
    }
    let steps = [
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("1-dropped")),
        (F24, Some("2-menu")),
        (ArrowDown, Some("3-take")),
        (Enter, None),
        (F24, Some("4-taken")),
        (KeyQ, None),
        (KeyQ, None),
        (KeyQ, None),
        (KeyQ, None),
        (F24, Some("5-behind")),
    ];
    let storey = sim.storey();
    let point = storey.centre(at(12, 13)).with_y(storey.floor(0));
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 60 + 16 * 12 + 5 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}

/// Let the enemy land blows, treat the wound, then look at the camera.
#[allow(clippy::too_many_arguments)]
fn drive_heal(
    mut frame: Local<u32>,
    mut commands: Commands,
    (canvas, out): (Res<Canvas>, Res<Out>),
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut sim: ResMut<BattleSim>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    *frame += 1;
    let (Ok(mut window), Ok((camera, eye))) = (windows.single_mut(), cameras.single()) else {
        return;
    };
    if *frame == 50 && sim.battle().is_some_and(|b| b.active() == Some(UnitId(11))) {
        let order = Command::Attack {
            unit: UnitId(11),
            target: UnitId(2),
        };
        while sim
            .battle()
            .is_some_and(|b| b.check(sim.state().grid(), order).is_ok())
        {
            sim.send(order);
        }
        sim.send(Command::EndTurn);
    }
    let steps = [
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, None),
        (F24, Some("1-hurt")),
        (F24, Some("2-menu")),
        (ArrowUp, Some("3-treat")),
        (Enter, None),
        (F24, Some("4-treated")),
        (F24, None),
        (F24, Some("5-camera")),
    ];
    let step = frame.saturating_sub(60) / 16;
    let target = if step < 10 { at(12, 13) } else { at(9, 13) };
    let storey = sim.storey();
    let point = storey.centre(target).with_y(storey.floor(0));
    window.set_cursor_position(camera.world_to_viewport(eye, point).ok());
    mouse.reset_all();
    if *frame == 60 + 16 * 6 + 5 {
        mouse.press(MouseButton::Right);
    }
    if play(
        *frame,
        &steps,
        &mut keys,
        &mut commands,
        (&canvas.0, &out.0),
    ) {
        exit.write(AppExit::Success);
    }
}
