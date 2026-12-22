//! Canopy daylight for the tactical view. Lighting never reads the game grid.
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    camera::{Hdr, visibility::RenderLayers},
    light::CascadeShadowConfigBuilder,
    pbr::{ContactShadows, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

use crate::{
    battle_view::{BattlePaused, BattleSim, UnitMarker},
    camera::{CameraFocus, CameraRig},
};

/// Shared by the Canopy and the room tone. Only *shown* creatures count.
/// Fog has already applied the floor cut and checked the whole walk segment.
#[derive(Resource, Default)]
pub(crate) struct Disturbance {
    generation: u64,
    strength: f32,
    elapsed: f32,
}

impl Disturbance {
    pub(crate) fn amount(&self) -> f32 {
        // Slow, uneven breathing. No flashing or camera movement.
        self.strength * (0.84 + 0.16 * (self.elapsed * 1.25).sin())
    }

    fn advance(&mut self, count: usize, dt: f32) {
        let target = match count {
            0 => 0.,
            1 => 0.74,
            _ => 1.,
        };
        let step = dt * if count == 0 { 0.32 } else { 0.55 };
        self.strength += (target - self.strength).clamp(-step, step);
        if self.strength == 0. {
            self.elapsed = 0.;
        } else {
            self.elapsed += dt;
        }
    }
}

pub(super) fn observe(
    sim: Option<Res<BattleSim>>,
    paused: Option<Res<BattlePaused>>,
    time: Res<Time>,
    units: Query<(&UnitMarker, &Visibility)>,
    mut disturbance: ResMut<Disturbance>,
) {
    let Some(sim) = sim.filter(|_| paused.is_none()) else {
        *disturbance = default();
        return;
    };
    if disturbance.generation != sim.generation() {
        *disturbance = Disturbance {
            generation: sim.generation(),
            ..default()
        };
    }
    let count = sim
        .battle()
        .filter(|b| b.outcome().is_none())
        .map_or(0, |battle| {
            units
                .iter()
                .filter(|(marker, visibility)| {
                    **visibility != Visibility::Hidden
                        && battle.unit(marker.0).is_some_and(|u| u.kind().is_horror())
                })
                .take(2)
                .count()
        });
    disturbance.advance(count, time.delta_secs());
}

// The tactical camera sees layer zero. The sun also sees the glazing
// bars above the cutaway so their shadows survive changes of floor.
pub(crate) const ROOF_LAYER: usize = 1;

fn daylight() -> Transform {
    Transform::from_xyz(8., 13., -11.).looking_at(Vec3::ZERO, Vec3::Y)
}

/// The city owns the same sun during flights. Always derive the disturbed
/// pose from the original daylight so the rotation never accumulates.
pub(super) fn section_light(
    sim: Option<Res<BattleSim>>,
    paused: Option<Res<BattlePaused>>,
    (keys, menu, view): (
        crate::controls::Keyboard,
        Option<Res<crate::battle_view::Menu>>,
        Option<Res<crate::View>>,
    ),
    mut steady: Local<bool>,
    disturbance: Res<Disturbance>,
    mut lights: Query<(&mut Transform, &mut DirectionalLight)>,
    mut last: Local<Option<(Option<sim::sites::Location>, bool, f32)>>,
) {
    // Restore ordinary daylight before the outbound flight saves this
    // transform. Leave the city rig alone on subsequent frames.
    if paused.is_some() && last.is_none() {
        return;
    }
    if paused.is_none()
        && crate::battle_view::free(menu)
        && keys.pressed(crate::controls::Bind::Steady)
    {
        *steady = !*steady;
    }
    let gallery =
        sim.as_ref().is_some_and(|s| s.is_orchard()) && view.is_some_and(|v| !v.0.shows(1));
    let site = sim.and_then(|s| s.location());
    let amount = if *steady { 0. } else { disturbance.amount() };
    let previous = last.replace((site, gallery, amount));
    if paused.is_some() {
        *last = None;
    }
    if previous == Some((site, gallery, amount)) {
        return;
    }
    let (tint, lux) = if gallery {
        (Color::srgb(0.64, 0.82, 0.95), 1450.)
    } else {
        site.map_or((Color::srgb(1., 0.93, 0.81), 10500.), section_sun)
    };
    for (mut pose, mut sun) in &mut lights {
        pose.rotation = Quat::from_rotation_y(-0.48 * amount) * daylight().rotation;
        sun.color = tint.mix(&Color::srgb(0.57, 0.77, 1.), amount);
        sun.illuminance = lux * (1. - 0.19 * amount);
    }
}
pub(crate) fn section_sun(site: sim::sites::Location) -> (Color, f32) {
    use sim::sites::Architecture::*;
    if site.floor() < 0 {
        return (Color::srgb(0.71, 0.79, 0.97), 2500.);
    }
    match site.area().architecture() {
        Residential => (Color::srgb(1., 0.81, 0.64), 7810.),
        Garden if site.area() == sim::sites::Area::Glasshouse => {
            (Color::srgb(1., 0.923, 0.77), 13800.)
        }
        Garden => (Color::srgb(0.92, 1., 0.85), 9480.),
        _ => (Color::srgb(1., 0.93, 0.81), 10500.),
    }
}
pub(super) fn setup_camera_and_light(
    mut commands: Commands,
    focus: Res<CameraFocus>,
    rig: Res<CameraRig>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let mut camera = commands.spawn((
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.095, 0.17, 0.21)),
            ..default()
        },
        rig.transform(focus.0),
        Hdr,
        Msaa::Off,
        Fxaa::default(),
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            radius: 0.51,
            ..default()
        },
        ContactShadows {
            length: 0.26,
            thickness: 0.055,
            linear_steps: 12,
        },
        DistanceFog {
            color: Color::srgba(0.60, 0.79, 0.85, 0.18),
            falloff: FogFalloff::Linear {
                start: 12.,
                end: 65.,
            },
            ..default()
        },
    ));
    // Headless map tests have no image assets.
    if let Some(mut images) = images {
        camera.insert(GeneratedEnvironmentMapLight {
            environment_map: images.add(canopy()),
            intensity: 960.,
            ..default()
        });
    }
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.72, 0.87, 1.0),
        brightness: 300.,
        ..default()
    });
    commands.spawn((
        RenderLayers::default().with(ROOF_LAYER),
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.81),
            illuminance: 10500.,
            shadow_maps_enabled: true,
            contact_shadows_enabled: true,
            shadow_depth_bias: 0.008,
            shadow_normal_bias: 1.3,
            ..default()
        },
        // Keep one cascade close to the squad at minimum zoom distance.
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 11.,
            maximum_distance: CameraRig::MAX_DISTANCE + 34.,
            ..default()
        }
        .build(),
        daylight(),
    ));
}

/// A small reflection source, filtered once by Bevy. The bright roof panels,
/// cool horizon and warm paving are independent of what fog of war hides.
fn canopy() -> Image {
    const SIDE: u32 = 64;
    let mut pixels = Vec::new();
    for face in 0..6 {
        for y in 0..SIDE {
            for x in 0..SIDE {
                let v = (y as f32 + 0.5) / SIDE as f32;
                let rgba = match face {
                    2 if x % 16 < 2 || y % 16 < 2 => [65, 110, 125, 255],
                    2 => [244, 251, 255, 255],
                    3 => [54, 43, 31, 255],
                    _ if v < 0.30 => [151, 207, 242, 255],
                    _ if v < 0.46 => [72, 130, 157, 255],
                    _ if v < 0.62 => [23, 54, 50, 255],
                    _ => [54, 43, 31, 255],
                };
                pixels.extend(rgba);
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::all(),
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        battle::{Battle, Side, Unit, UnitKind},
        grid::GridPos,
        prototype_map::prototype_map,
        replay::SimState,
        turn::UnitId,
    };

    #[test]
    fn daylight_follows_shown_creatures_and_recovers_without_drift() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        let mut units = Vec::new();
        let markers = [UnitKind::Standard, UnitKind::Silt, UnitKind::Window].map(|kind| {
            let i = units.len() as u16;
            let pos = GridPos {
                x: 2 + i,
                y: 2,
                z: 0,
            };
            let side = if i == 0 { Side::Squad } else { Side::Enemy };
            units.push(Unit::new(UnitId(i), side, pos, 6, 8).with_kind(kind));
            app.world_mut()
                .spawn((
                    UnitMarker(UnitId(i), pos),
                    if i == 0 {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                ))
                .id()
        });
        let start = SimState::mission(prototype_map(), 1, Battle::new(units), 0);
        let sun = app
            .world_mut()
            .spawn((daylight(), DirectionalLight::default()))
            .id();
        app.insert_resource(time)
            .insert_resource(BattleSim::new(start))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Disturbance>()
            .add_systems(Update, (observe, section_light).chain());
        let pose = |app: &App| app.world().get::<Transform>(sun).unwrap().rotation;
        let strength = |app: &App| app.world().resource::<Disturbance>().strength;
        app.update();
        assert_eq!(strength(&app), 0.);
        app.world_mut()
            .entity_mut(markers[2])
            .insert(Visibility::Inherited);
        for _ in 0..16 {
            app.update();
        }
        let one = strength(&app);
        assert!(one > 0.);
        assert_ne!(pose(&app), daylight().rotation);
        app.world_mut()
            .entity_mut(markers[1])
            .insert(Visibility::Inherited);
        for _ in 0..10 {
            app.update();
        }
        assert!(strength(&app) > one);
        for marker in &markers[1..] {
            app.world_mut()
                .entity_mut(*marker)
                .insert(Visibility::Hidden);
        }
        app.update();
        assert!(strength(&app) > 0.);
        for _ in 0..32 {
            app.update();
        }
        assert_eq!(pose(&app), daylight().rotation);
        assert_eq!(strength(&app), 0.);
        app.world_mut()
            .entity_mut(markers[1])
            .insert(Visibility::Inherited);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(crate::controls::Bind::Steady.default_key());
        app.update();
        assert_eq!(pose(&app), daylight().rotation);
        assert!(strength(&app) > 0.);
        app.world_mut().resource_mut::<BattleSim>().restart();
        app.world_mut()
            .entity_mut(markers[1])
            .insert(Visibility::Hidden);
        app.update();
        assert_eq!(strength(&app), 0.);
    }
}
