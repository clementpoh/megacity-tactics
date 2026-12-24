//! Share a single camera with battle picking and UI. The miniature sits
//! beyond the tactical far plane and has no entities in the battle grid.
use super::{CityLayer, landmarks, skyline, texture::Finish};
use crate::battle_view::BattlePaused;
use bevy::prelude::*;
use sim::heat::DistrictId;
use std::collections::BTreeMap;

const DURATION: f32 = 1.65;

/// The same trajectory is traversed in reverse after debrief.
#[derive(Resource)]
pub(super) struct Flight {
    target: Vec3,
    elapsed: f32,
}

impl Flight {
    pub fn new(building: sim::sites::Building) -> Self {
        Self {
            target: landmarks::address(building).target(),
            elapsed: 0.,
        }
    }
    fn progress(&self, inbound: bool) -> f32 {
        let t = (self.elapsed / DURATION).clamp(0., 1.);
        if inbound { t } else { 1. - t }
    }
}

pub(super) fn landmark(id: DistrictId) -> Vec3 {
    skyline::LANDMARKS
        .get(usize::from(id.0))
        .copied()
        .unwrap_or_default()
}

pub(super) fn advance(
    mut commands: Commands,
    time: Res<Time>,
    mut flight: ResMut<Flight>,
    city: Res<CityLayer>,
) {
    if flight.elapsed >= DURATION {
        if city.campaign.mission().is_some() {
            commands.remove_resource::<BattlePaused>();
        }
        commands.remove_resource::<Flight>();
    } else {
        flight.elapsed += time.delta_secs();
    }
}

#[derive(Component)]
pub(super) struct Haze;

fn smooth(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

fn haze(t: f32) -> f32 {
    smooth((0.15 - (t - 0.56).abs()) / 0.105)
}

fn approach(size: Vec2, target: Vec3, progress: f32) -> Transform {
    let start = overview(size);
    let t = smooth(progress / 0.56);
    let end = target + Vec3::new(0., 5., 5.6);
    // Clear intervening towers on the long flight to the Rim.
    let from =
        start.translation.lerp(end, t) + Vec3::Y * (target.length() * 0.18 * 4. * t * (1. - t));
    let look = FOCUS.lerp(target, smooth(progress / 0.51));
    Transform::from_translation(from).looking_at(look, Vec3::Y)
}

const FOCUS: Vec3 = Vec3::new(0., 1.67, 1.);

pub(super) const ORIGIN: Vec3 = Vec3::new(2048., 0., 0.);
#[derive(Component)]
pub(super) struct CityRoot;

pub(super) fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Haze,
        GlobalZIndex(100),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        bevy::ui::FocusPolicy::Pass,
        BackgroundColor(Color::NONE),
    ));
    let root = commands
        .spawn((
            CityRoot,
            Name::new("Daymark"),
            Transform::from_translation(ORIGIN),
            Visibility::Inherited,
        ))
        .id();
    let mist = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(1., 1.38, 1.62, 0.54),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mut finishes = BTreeMap::new();
    let mut material = |finish: Finish| {
        finishes
            .entry(finish)
            .or_insert_with(|| materials.add(finish.material(&mut images)))
            .clone()
    };
    super::motion::populate(&mut commands, root, &mut meshes, material(Finish::Enamel));
    landmarks::hall_lights(&mut commands, root);
    super::office::build(&mut commands, root, &mut meshes, &mut material, mist);
    for (label, batch, rotation) in [
        ("Inner wards", skyline::district(), Quat::IDENTITY),
        ("Outer city", skyline::rim(), landmarks::rim_rotation()),
        ("Glass canopy", skyline::canopy(), Quat::IDENTITY),
    ] {
        for (finish, mesh) in batch.surfaces() {
            let mut entity = commands.spawn((
                ChildOf(root),
                Name::new(format!("{label} {finish:?}")),
                Transform::from_rotation(rotation),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material(finish)),
            ));
            if finish == Finish::Canopy {
                entity.insert(bevy::light::NotShadowCaster);
            }
        }
    }
    commands.insert_resource(super::motion::Pools(material(Finish::Pool)));
    commands.insert_resource(Dusk {
        glass: material(Finish::Windows),
        canopy: material(Finish::Canopy),
    });
}

#[derive(Resource)]
pub(super) struct Dusk {
    glass: Handle<StandardMaterial>,
    canopy: Handle<StandardMaterial>,
}

// Limit dusk to the miniature. Restore both shared finishes on leaving the title.
pub(super) fn dusk(
    title: Option<Res<super::title::Menu>>,
    preferences: Option<Res<super::title::Preferences>>,
    time: Res<Time>,
    handles: Res<Dusk>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut active: Local<bool>,
) {
    if title.is_none() && !*active {
        return;
    }
    *active = title.is_some();
    let t = if preferences.is_some_and(|p| p.still) {
        0.
    } else {
        time.elapsed_secs()
    };
    let glow = if *active {
        0.16 + 0.34 * (t / 14.).min(1.)
    } else {
        0.
    };
    if let Some(mut glass) = materials.get_mut(&handles.glass) {
        glass.emissive = LinearRgba::rgb(glow, 0.52 * glow, 0.14 * glow);
    }
    if let Some(mut canopy) = materials.get_mut(&handles.canopy) {
        let blink =
            1. - 0.085 * (t * 3.3).cos().max(0.).powi(36) * (t * 0.38).sin().max(0.).powi(8);
        canopy.base_color = if *active {
            Color::srgb(0.99 * blink, 0.72 * blink, 0.74 * blink)
        } else {
            Color::WHITE
        };
    }
}

fn panorama(size: Vec2, t: f32) -> Transform {
    let aspect = size.x / size.y.max(1.);
    let distance = 22. + (1.6 - aspect).max(0.) * 9.;
    let angle = 0.29 + 0.145 * (0.063 * t).sin();
    let eye = Vec3::new(
        angle.sin() * distance,
        7.9 + 0.34 * (0.084 * t).sin(),
        angle.cos() * distance,
    );
    let mut pose = Transform::from_translation(eye).looking_at(Vec3::new(0., 4.2, 0.), Vec3::Y);
    pose.rotate_local_y(0.18 * aspect.min(2.));
    pose
}

pub(super) fn overview(size: Vec2) -> Transform {
    let distance = (1.28 * size.y / size.x.max(1.)).clamp(1., 1.55);
    let focus = FOCUS;
    Transform::from_translation(focus + Vec3::new(0., 12.5, 33.6) * distance)
        .looking_at(focus, Vec3::Y)
}

#[derive(Default)]
pub(super) struct Street {
    dusk: bool,
    indoors: bool,
    saved: Option<(DistanceFog, Transform, Color, f32)>,
}
#[allow(clippy::too_many_arguments)]
pub(super) fn frame(
    flight: Option<Res<Flight>>,
    selection: Res<super::Selection>,
    trial: Option<Res<super::PlayingTrial>>,
    mut veil: Query<&mut BackgroundColor, With<Haze>>,
    time: Res<Time>,
    city: Res<CityLayer>,
    windows: Query<&Window>,
    mut roots: Query<&mut Visibility, With<CityRoot>>,
    mut cameras: Query<(&mut Transform, &mut DistanceFog), With<Camera3d>>,
    mut lights: Query<(&mut Transform, &mut DirectionalLight), Without<Camera3d>>,
    mut street: Local<Street>,
    title: Option<Res<super::title::Menu>>,
    preferences: Option<Res<super::title::Preferences>>,
) {
    let (Ok((mut camera, mut fog)), Ok((mut sun, mut light)), Ok(window)) =
        (cameras.single_mut(), lights.single_mut(), windows.single())
    else {
        return;
    };
    let site = trial
        .as_ref()
        .and_then(|t| t.0)
        .or_else(|| city.campaign.mission().map(|plan| plan.location));
    let inbound = site.is_some() || trial.is_some();
    let t = flight
        .as_ref()
        .map_or(if inbound { 1. } else { 0. }, |f| f.progress(inbound));
    let visible = t < 0.56;
    if let Ok(mut color) = veil.single_mut() {
        color.set_if_neq(BackgroundColor(Color::srgba(1., 0.94, 0.8, haze(t))));
    }
    for mut v in &mut roots {
        v.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if visible {
        let entering = street.saved.is_none();
        if entering {
            street.saved = Some((fog.clone(), *sun, light.color, light.illuminance));
        }
        if title.is_some() {
            street.dusk = true;
            let t = if preferences.is_some_and(|p| p.still) {
                0.
            } else {
                time.elapsed_secs()
            };
            let mut pose = panorama(window.size(), t);
            pose.translation += ORIGIN;
            *camera = pose;
            fog.color = Color::srgb(0.96, 0.57, 0.36);
            fog.falloff = FogFalloff::Linear {
                start: 18.,
                end: 84.,
            };
            *sun = Transform::from_xyz(14., 6., -8.).looking_at(Vec3::ZERO, Vec3::Y);
            light.color = Color::srgb(1., 0.67, 0.38);
            light.illuminance = 7200.;
            return;
        }
        let indoors = selection.screen == super::hud::Screen::Office;
        if entering || street.dusk || indoors != street.indoors {
            street.indoors = indoors;
            street.dusk = false;
            *fog = DistanceFog {
                color: Color::srgb(0.95, 0.83, 0.69),
                falloff: FogFalloff::Linear {
                    start: if indoors { 115. } else { 36. },
                    end: if indoors { 145. } else { 108. },
                },
                ..default()
            };
            light.color = Color::srgb(1., 0.9, 0.72);

            *sun = Transform::from_xyz(-14., 10., -3.).looking_at(Vec3::ZERO, Vec3::Y);
        }
        light.illuminance = 14500. + 900. * (time.elapsed_secs() * 0.37).sin();
        let mut pose = if indoors {
            // The undercity is lit by the room lamps. Keep some fill on the stone frame.
            light.illuminance = 2800.;
            super::office::camera(
                window.size(),
                selection.office,
                super::office::below(&city.campaign),
            )
        } else if let super::hud::Screen::File(site) = selection.screen {
            let mut camera = landmarks::address(site).camera(window.size());
            // Shift the subject into the open part of the frame beside the dossier.
            let right = *camera.right();
            camera.translation -= right
                * camera
                    .translation
                    .distance(landmarks::address(site).target())
                * 0.196;
            camera
        } else if let super::hud::Screen::Tour(index) = selection.screen {
            landmarks::SITES[index].camera(window.size())
        } else {
            approach(
                window.size(),
                flight.as_ref().map_or(FOCUS, |f| f.target),
                t,
            )
        };
        pose.translation += ORIGIN;
        *camera = pose;
    } else {
        // The normal street rig writes the base pose every Update.
        if flight.is_some() {
            let rise = 1. - smooth((t - 0.51) / 0.49);
            let back = *camera.back();
            camera.translation += (Vec3::Y * 4. + back * 2.) * rise;
            camera.rotate_local_x(-0.2 * rise);
        }
        if let Some((f, t, c, i)) = street.saved.take() {
            *fog = f;
            *sun = t;
            (light.color, light.illuminance) = site.map_or((c, i), crate::lighting::section_sun);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_flight_reverses_to_the_same_overview_and_hides_the_camera_cut() {
        let size = Vec2::new(1280., 720.);
        let start = overview(size);
        assert_eq!(haze(0.), 0.);
        assert_eq!(haze(0.56), 1.);
        assert_eq!(haze(1.), 0.);
        for building in sim::sites::Building::all() {
            let mut flight = Flight::new(building);
            assert_eq!(flight.progress(true), 0.);
            let close = approach(size, flight.target, 0.56);
            assert!(close.translation.distance(flight.target) < 9.);
            flight.elapsed = DURATION;
            let end = approach(size, flight.target, flight.progress(false));
            assert_eq!(end, start);
        }
    }
}
