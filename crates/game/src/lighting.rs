//! Canopy daylight for the tactical view. Lighting never reads the game grid.
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    camera::{Hdr, visibility::RenderLayers},
    light::CascadeShadowConfigBuilder,
    light::EnvironmentMapLight,
    pbr::{ContactShadows, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
        },
        view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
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
    Mood::of(site).sun
}
const FILL: f32 = 300.;
const REFLECTION: f32 = 960.;

fn daylight_haze() -> DistanceFog {
    DistanceFog {
        color: Color::srgba(0.60, 0.79, 0.85, 0.18),
        falloff: FogFalloff::Linear {
            start: 12.,
            end: 65.,
        },
        ..default()
    }
}

/// Light for one kind of address. Fill and reflections drop so the main source
/// sets the contrast: lamps below ground, late sun in the flats, noon in the
/// markets. Civic halls, works and gardens stay the brightest.
#[derive(Clone, Copy)]
struct Mood {
    sun: (Color, f32),
    fill: f32,
    reflection: f32,
    haze: Color,
    /// Distances past the framed ground, so zooming never fogs the squad.
    reach: (f32, f32),
    grade: Graded,
}

impl Mood {
    fn of(site: sim::sites::Location) -> Self {
        use sim::sites::{Architecture, Area};
        let shaft = Self {
            sun: (Color::srgb(0.62, 0.76, 1.), 1500.),
            fill: 200.,
            reflection: 380.,
            haze: Color::srgba(0.25, 0.31, 0.34, 0.55),
            reach: (6., 40.),
            grade: Graded {
                glow: 0.11,
                exposure: 0.4,
                saturation: 1.06,
            },
        };
        // Daylight already fills the frame, so only the lamps may spread. Dim
        // the light, never the exposure: that would dim the move outlines too.
        let day = Graded {
            glow: 0.05,
            exposure: 0.,
            saturation: 0.98,
        };
        let hall = Self {
            sun: (Color::srgb(1., 0.93, 0.81), 9900.),
            fill: 175.,
            reflection: 560.,
            haze: Color::srgba(0.60, 0.79, 0.85, 0.18),
            reach: (8., 60.),
            grade: day,
        };
        match site.area().architecture() {
            // Pax keeps its cells evenly lit, with nowhere to hide.
            _ if site.area() == Area::Detention => Self {
                sun: (Color::srgb(0.80, 0.88, 1.), 2300.),
                fill: 235.,
                haze: Color::srgba(0.30, 0.35, 0.37, 0.45),
                ..shaft
            },
            _ if site.floor() < 0 => shaft,
            Architecture::Residential => Self {
                sun: (Color::srgb(1., 0.85, 0.70), 6750.),
                fill: 133.,
                reflection: 440.,
                haze: Color::srgba(0.86, 0.68, 0.55, 0.25),
                reach: (8., 60.),
                grade: day,
            },
            Architecture::Arcade => Self {
                sun: (Color::srgb(1., 0.91, 0.76), 8800.),
                fill: 130.,
                reflection: 440.,
                haze: Color::srgba(0.66, 0.80, 0.85, 0.22),
                reach: (8., 60.),
                grade: day,
            },
            Architecture::Garden if site.area() == Area::Glasshouse => Self {
                sun: (Color::srgb(1., 0.923, 0.77), 12600.),
                ..hall
            },
            Architecture::Garden => Self {
                sun: (Color::srgb(0.92, 1., 0.85), 9000.),
                ..hall
            },
            // Dark steel decks need more fill to stay readable.
            Architecture::Works => Self {
                sun: (hall.sun.0, 10500.),
                fill: 255.,
                reflection: 840.,
                ..hall
            },
            Architecture::Civic => hall,
        }
    }

    fn haze(&self, focus: f32) -> DistanceFog {
        DistanceFog {
            color: self.haze,
            falloff: FogFalloff::Linear {
                start: focus + self.reach.0,
                end: focus + self.reach.1,
            },
            ..default()
        }
    }
}

/// The camera settings of the mood it carries, so only these are undone.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) struct Graded {
    glow: f32,
    exposure: f32,
    saturation: f32,
}

impl Graded {
    /// Only the lamp housings and lit panes are bright enough to spread.
    fn bloom(self) -> Bloom {
        Bloom {
            intensity: self.glow,
            low_frequency_boost: 0.45,
            ..Bloom::NATURAL
        }
    }

    fn grading(self) -> ColorGrading {
        ColorGrading {
            global: ColorGradingGlobal {
                exposure: self.exposure,
                post_saturation: self.saturation,
                ..default()
            },
            shadows: ColorGradingSection {
                saturation: 0.95,
                ..default()
            },
            midtones: ColorGradingSection {
                contrast: 1.06,
                ..default()
            },
            ..default()
        }
    }
}

/// How far the view travels before it meets the entry floor. A level view
/// never does, so it takes the furthest the player can zoom out.
fn framed(pose: &Transform) -> f32 {
    let drop = -pose.forward().y;
    if drop <= 0. {
        return CameraRig::MAX_DISTANCE;
    }
    (pose.translation.y / drop).clamp(CameraRig::MIN_DISTANCE, CameraRig::MAX_DISTANCE)
}

/// Follows `section_light`: the city view saves the camera's haze when the
/// outbound flight starts, so a paused battle hands back the Canopy settings.
#[allow(clippy::type_complexity)]
pub(super) fn section_mood(
    mut commands: Commands,
    sim: Option<Res<BattleSim>>,
    paused: Option<Res<BattlePaused>>,
    ambient: Option<ResMut<GlobalAmbientLight>>,
    mut cameras: Query<
        (
            Entity,
            &Transform,
            &mut DistanceFog,
            Option<&mut EnvironmentMapLight>,
            Option<&Graded>,
        ),
        With<Camera3d>,
    >,
) {
    let mood = sim
        .filter(|_| paused.is_none())
        .and_then(|s| s.location())
        .map(Mood::of);
    let mut changed = false;
    for (camera, pose, mut fog, reflections, graded) in &mut cameras {
        if mood.is_none() && graded.is_none() {
            continue;
        }
        changed = true;
        *fog = mood
            .as_ref()
            .map_or_else(daylight_haze, |m| m.haze(framed(pose)));
        if let Some(mut light) = reflections {
            light.intensity = mood.as_ref().map_or(REFLECTION, |m| m.reflection);
        }
        let wanted = mood.map(|m| m.grade);
        if wanted == graded.copied() {
            continue;
        }
        let mut camera = commands.entity(camera);
        if let Some(grade) = wanted {
            camera.insert((grade, grade.bloom(), grade.grading()));
        } else {
            camera
                .remove::<(Graded, Bloom)>()
                .insert(ColorGrading::default());
        }
    }
    if changed && let Some(mut ambient) = ambient {
        ambient.brightness = mood.map_or(FILL, |m| m.fill);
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
        daylight_haze(),
    ));
    // Headless map tests have no image assets.
    if let Some(mut images) = images {
        camera.insert(GeneratedEnvironmentMapLight {
            environment_map: images.add(canopy()),
            intensity: REFLECTION,
            ..default()
        });
    }
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.72, 0.87, 1.0),
        brightness: FILL,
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

    #[test]
    fn each_mood_replaces_the_last_and_a_pause_puts_the_camera_back() {
        let plan = |name| {
            crate::playtest::sections()
                .find(|(section, _)| *section == name)
                .unwrap()
                .1
        };
        let mut app = App::new();
        let mut battle = BattleSim::new(plan("senate").start());
        battle.launch(plan("senate"));
        app.insert_resource(battle)
            .insert_resource(GlobalAmbientLight {
                brightness: FILL,
                ..default()
            })
            .add_systems(Update, section_mood);
        let pose = CameraRig::default().transform((12., 12.));
        let camera = app
            .world_mut()
            .spawn((Camera3d::default(), pose, daylight_haze()))
            .id();
        let state = |app: &App| {
            let FogFalloff::Linear { start, .. } =
                app.world().get::<DistanceFog>(camera).unwrap().falloff
            else {
                panic!("linear haze");
            };
            let bloom = app.world().get::<Bloom>(camera).is_some();
            let fill = app.world().resource::<GlobalAmbientLight>().brightness;
            (start, bloom, fill)
        };
        let canopy = (12., false, FILL);
        app.update();
        let (start, bloom, fill) = state(&app);
        assert!(start > canopy.0 && bloom && fill < FILL);
        let bright = fill;

        app.world_mut()
            .resource_mut::<BattleSim>()
            .launch(plan("caisson"));
        app.update();
        let (start, bloom, fill) = state(&app);
        assert!(start > framed(&pose), "haze starts beyond the squad");
        assert!(bloom && fill != bright);

        // Straight from one lit address to another, without a pause between.
        let grade = |app: &App| *app.world().get::<Graded>(camera).unwrap();
        let below = grade(&app);
        app.world_mut()
            .resource_mut::<BattleSim>()
            .launch(plan("residence"));
        app.update();
        assert!(grade(&app) != below);
        let glow = app.world().get::<Bloom>(camera).unwrap().intensity;
        assert_eq!(glow, grade(&app).glow);

        app.insert_resource(BattlePaused);
        app.update();
        assert_eq!(state(&app), canopy);
    }

    #[test]
    fn only_basements_are_darker_than_the_homes() {
        use sim::sites::Architecture::Residential;
        let sites = || sim::sites::Building::all().flat_map(sim::sites::Building::locations);
        let home = sites()
            .find(|s| s.area().architecture() == Residential)
            .map(|s| Mood::of(s).sun.1)
            .unwrap();
        for site in sites() {
            let sun = Mood::of(site).sun.1;
            let below = site.floor() < 0 || site.area() == sim::sites::Area::Detention;
            assert_eq!(sun < home, below, "{site:?}");
        }
    }

    #[test]
    fn haze_distance_stays_in_the_zoom_range_even_for_a_level_view() {
        for y in [-1., -0.01, 0., 0.5] {
            let pose = Transform::from_xyz(0., 3., 0.).looking_to(Vec3::new(1., y, 0.), Vec3::Y);
            let reach = framed(&pose);
            assert!((CameraRig::MIN_DISTANCE..=CameraRig::MAX_DISTANCE).contains(&reach));
        }
    }
}
