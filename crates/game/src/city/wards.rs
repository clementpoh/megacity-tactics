//! What each ward shows of its own condition. Spread empties the streets, drains the colour
//! and puts out the lights, until the wrong ones come on. Heat brings press vans and Pax
//! patrols, and an inquiry a cordon. Everything here reads the campaign and changes nothing.
use super::{
    CityLayer, day,
    geometry::*,
    landmarks::{self, address},
    motion::Motion,
    skyline,
    texture::Finish,
    view::{CityRoot, Flight, ORIGIN},
};
use bevy::prelude::*;
use sim::{
    city::Campaign,
    heat::{DistrictId, EXPOSE_AT},
    pressure::{FLOODED, INFILTRATED, OUTBREAK},
};
use std::{collections::BTreeMap, f32::consts::FRAC_PI_2};

pub(super) const WARDS: [DistrictId; 4] =
    [DistrictId(0), DistrictId(1), DistrictId(2), DistrictId(3)];

const PAX_NAVY: Paint = SUN.tint(0x1b2f5c);
/// An inquiry closes a ward with literal red tape.
const TAPE: Paint = SUN.tint(0xd8342c);
const PRESS_CYAN: Paint = SUN.tint(0x22b9dc);

/// The part of a ward's condition that the map draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mood {
    /// 0 for a healthy ward. 1, 2 and 3 follow the steps that change its missions.
    pub gloom: usize,
    pub vans: usize,
    pub patrols: usize,
    pub cordon: bool,
}

impl Mood {
    pub fn of(c: &Campaign, ward: DistrictId) -> Self {
        Self::read(
            c.conditions(ward).spread,
            c.heat(ward),
            c.press_threshold(),
            c.closed_for(ward).is_some(),
        )
    }

    fn read(spread: u8, heat: u32, press: u32, cordon: bool) -> Self {
        let watched = heat >= press;
        let exposed = heat >= EXPOSE_AT;
        Self {
            gloom: [INFILTRATED, FLOODED, OUTBREAK]
                .into_iter()
                .filter(|&step| spread >= step)
                .count(),
            vans: match (watched, exposed) {
                (_, true) => 4,
                (true, _) => 2,
                _ => 0,
            },
            patrols: match (cordon || exposed, watched) {
                (true, _) => 3,
                (_, true) => 1,
                _ => 0,
            },
            cordon,
        }
    }

    /// How much of the ordinary traffic is out, of `LIFE`.
    fn life(self) -> usize {
        [LIFE, 3, 1, 0][self.gloom]
    }

    fn shows(self, sign: Sign) -> bool {
        match sign {
            // Nobody drives or strolls through a police line.
            Sign::Car(i) | Sign::Person(i) => i < self.life() && !self.cordon,
            Sign::Van(i) => i < self.vans,
            Sign::Patrol(i) => i < self.patrols,
            Sign::Cordon => self.cordon,
            Sign::Wrong(step) => self.gloom >= step,
        }
    }
}

const LIFE: usize = 6;
const BOULEVARDS: [f32; 2] = [14.84, 18.52];

/// Scenery that comes and goes with its ward's mood.
#[derive(Component, Clone, Copy)]
pub(super) struct Shown {
    ward: usize,
    sign: Sign,
}

impl Shown {
    pub fn person(ward: usize, i: usize) -> Self {
        Self {
            ward,
            sign: Sign::Person(i % LIFE),
        }
    }
}

#[derive(Clone, Copy)]
enum Sign {
    Car(usize),
    Person(usize),
    Van(usize),
    Patrol(usize),
    Cordon,
    Wrong(usize),
}

/// The finishes of each ward's houses, so one ward can fade without the others.
#[derive(Resource)]
pub(super) struct Facades(Vec<(usize, Finish, Handle<StandardMaterial>)>);

impl Facades {
    /// The windows of a ward stay darker at night the further it has gone.
    pub fn windows(&self) -> impl Iterator<Item = (usize, &Handle<StandardMaterial>)> {
        self.0
            .iter()
            .filter(|(_, finish, _)| *finish == Finish::Windows)
            .map(|(ward, _, handle)| (*ward, handle))
    }
}

pub(super) fn lamps(gloom: usize) -> f32 {
    [1., 0.55, 0.2, 0.][gloom]
}

fn faded(finish: Finish, gloom: usize) -> Color {
    let k = gloom as f32 / 3.;
    let healthy = Vec3::ONE;
    let sick = if finish == Finish::Windows {
        Vec3::new(0.10, 0.11, 0.14)
    } else {
        Vec3::new(0.40, 0.44, 0.53)
    };
    let c = healthy.lerp(sick, k);
    Color::linear_rgb(c.x, c.y, c.z)
}

/// Where a ward's crowd, vans and barriers gather, and how far they keep from the middle.
fn square(ward: usize) -> (Vec3, f32) {
    match ward {
        0 => (Vec3::ZERO, 7.8),
        1 => (skyline::BASIN, 4.05),
        2 => (skyline::FARM, 4.45),
        _ => (skyline::MARKET, 3.55),
    }
}

/// The compass direction of a ward from the Hub.
fn heading(ward: usize) -> f32 {
    [2., -1., 1., 0.][ward] * FRAC_PI_2
}

fn van() -> Batch {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    m.block(up(0.17), v(0.62, 0.24, 0.27), 0., PRESS_CYAN);
    m.block(up(0.30), v(0.62, 0.035, 0.28), 0., IVORY);
    m.block(
        v(0.25, 0.21, 0.),
        v(0.13, 0.13, 0.275),
        0.,
        GLASS.tint(0x1c3440),
    );
    for x in [-0.19, 0.19] {
        m.block(v(x, 0.05, 0.), v(0.1, 0.1, 0.29), 0., GLASS.tint(0x1f303b));
    }
    // A raised mast and dish tell a van from a taxi at this size.
    m.block(v(-0.14, 0.52, 0.), v(0.03, 0.42, 0.03), 0., SHADE);
    m.drum(v(-0.14, 0.70, 0.), 0.04, 0.17, 0.09, 10, IVORY);
    m
}

fn patrol() -> Batch {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    m.block(up(0.11), v(0.54, 0.15, 0.25), 0., PAX_NAVY);
    m.block(up(0.125), v(0.545, 0.05, 0.255), 0., IVORY);
    m.block(up(0.225), v(0.3, 0.1, 0.22), 0., GLASS.tint(0x1c3440));
    for x in [-0.17, 0.17] {
        m.block(
            v(x, 0.04, 0.),
            v(0.09, 0.08, 0.265),
            0.,
            GLASS.tint(0x1f303b),
        );
    }
    m
}

/// Where Pax closes a ward's two boulevards: across the middle and at both ends.
fn roadblocks(ward: usize) -> impl Iterator<Item = (Vec3, f32)> {
    BOULEVARDS.into_iter().flat_map(move |r| {
        [-0.62, 0.12, 0.62].map(|a| {
            let a = heading(ward) + a;
            (radial(a) * r, a + FRAC_PI_2)
        })
    })
}

fn cordon(ward: usize) -> Batch {
    let mut m = Batch::enamel();
    let v = Vec3::new;
    let (centre, r) = square(ward);
    let r = r + 0.75;
    let half = if ward == 0 { 0.62 } else { 1.02 };
    let count = (2. * half * r / 0.33) as i32;
    for i in 0..count {
        let a = half * (2. * (i as f32 + 0.5) / count as f32 - 1.);
        let p = centre + radial(a) * r;
        let paint = if i % 2 == 0 { PAX_NAVY } else { IVORY };
        m.block(p + up(0.34), v(0.33, 0.15, 0.07), a, paint);
        m.block(p + up(0.47), v(0.34, 0.11, 0.08), a, TAPE);
        m.block(p + up(0.15), v(0.05, 0.3, 0.05), a, SHADE);
    }
    for (p, yaw) in roadblocks(ward).filter(|(p, _)| !landmarks::reserved(*p, 0.4)) {
        for i in -2..=2 {
            let q = p + tangent(yaw) * 0.26 * i as f32;
            let paint = if i % 2 == 0 { PAX_NAVY } else { IVORY };
            m.block(q + up(0.42), v(0.26, 0.24, 0.1), yaw, paint);
            m.block(q + up(0.6), v(0.27, 0.12, 0.11), yaw, TAPE);
            m.block(q + up(0.2), v(0.06, 0.4, 0.06), yaw, SHADE);
        }
    }
    // A checkpoint booth where the road meets the line.
    let booth = centre + radial(half) * r;
    m.block(booth + up(0.36), v(0.42, 0.72, 0.42), half, PAX_NAVY);
    m.block(
        booth + up(0.47),
        v(0.43, 0.2, 0.43),
        half,
        GLASS.tint(0x9fd9e2),
    );
    m.block(booth + up(0.75), v(0.52, 0.07, 0.52), half, IVORY);
    m
}

fn bulb() -> Mesh {
    let mut m = Batch::enamel();
    m.drum(Vec3::ZERO, 0.03, 0.075, 0.06, 6, SUN.tint(0xffffff));
    m.drum(up(0.06), 0.075, 0.03, 0.06, 6, SUN.tint(0xffffff));
    m.mesh()
}

/// A diamond over the property with the open case, on a thin staff.
fn pin() -> Mesh {
    let mut m = Batch::enamel();
    let ink = SUN.tint(0x0b1d26);
    m.drum(Vec3::ZERO, 0.04, 0.04, 0.5, 6, ink);
    m.drum(up(0.30), 0., 0.48, 0.55, 4, ink);
    m.drum(up(0.85), 0.48, 0., 0.55, 4, ink);
    let amber = SUN.tint(0xffa800);
    for a in 0..4 {
        // The bright faces sit just proud of the dark edges.
        let (l, r) = (
            radial(a as f32 * FRAC_PI_2 + 0.1),
            radial((a + 1) as f32 * FRAC_PI_2 - 0.1),
        );
        let mid = up(0.85);
        for tip in [up(1.33), up(0.37)] {
            let out = (l + r) * 0.02;
            let (p, q) = (mid + l * 0.465 + out, mid + r * 0.465 + out);
            let quad = if tip.y > mid.y {
                [p, q, tip + out, tip + out]
            } else {
                [q, p, tip + out, tip + out]
            };
            m.quad(quad, amber);
        }
    }
    m.mesh()
}

/// Marks the property of the open case in one ward.
#[derive(Component)]
pub(super) struct Pin(DistrictId);

pub(super) fn populate(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &BTreeMap<Finish, Handle<StandardMaterial>>,
) {
    let mut facades = Vec::new();
    for (ward, id) in WARDS.into_iter().enumerate() {
        for (mut batch, rotation, outer) in [
            (skyline::homes(id), Quat::IDENTITY, false),
            (skyline::towers(id), landmarks::rim_rotation(), true),
        ] {
            // Cool shadow at street level leaves the roofline in the sun.
            // Keep campaign gloom independent on the shared material.
            let height = if outer { 5.5 } else { 2.7 };
            batch.shade_vertices(|p| 0.54 + 0.46 * (p.y / height).clamp(0., 1.));
            for (finish, mesh) in batch.surfaces() {
                let known = facades
                    .iter()
                    .find(|(w, f, _)| (*w, *f) == (ward, finish))
                    .map(|(_, _, h): &(usize, Finish, Handle<StandardMaterial>)| h.clone());
                let handle = known.unwrap_or_else(|| {
                    // Share the baked textures. Only the tint belongs to the ward.
                    let shared = finishes
                        .get(&finish)
                        .and_then(|h| materials.get(h))
                        .cloned()
                        .unwrap_or_default();
                    let own = materials.add(shared);
                    facades.push((ward, finish, own.clone()));
                    own
                });
                let mut facade = commands.spawn((
                    ChildOf(root),
                    Name::new(format!("Ward {ward} {finish:?}")),
                    Transform::from_rotation(rotation),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(handle),
                ));
                if outer {
                    facade.insert(bevy::light::NotShadowCaster);
                }
            }
        }
    }
    commands.insert_resource(Facades(facades));

    let glow = |c: LinearRgba| StandardMaterial {
        base_color: c.into(),
        unlit: true,
        fog_enabled: false,
        ..default()
    };
    let enamel = finishes.get(&Finish::Enamel).cloned().unwrap_or_default();
    // Too white and too cold for a city whose lamps are all amber.
    let wrong = materials.add(glow(LinearRgba::rgb(1.5, 1.75, 2.3)));
    let police = materials.add(glow(LinearRgba::rgb(0.25, 0.75, 3.2)));
    let flash = materials.add(glow(LinearRgba::rgb(4., 4., 4.)));
    let amber = materials.add(glow(LinearRgba::rgb(1.7, 1.7, 1.7)));

    let bulb = meshes.add(bulb());
    let van = meshes.add(van().mesh());
    let patrol = meshes.add(patrol().mesh());
    let cars: Vec<_> = [IVORY, CLAY, COPPER]
        .map(|p| meshes.add(super::motion::taxi(p).mesh()))
        .into();
    let coats: Vec<_> = [CLAY, SUN, COPPER]
        .map(|p| meshes.add(super::motion::walker(p).mesh()))
        .into();
    let hidden = Visibility::Hidden;

    for (ward, id) in WARDS.into_iter().enumerate() {
        let mut spawn = |mesh: &Handle<Mesh>,
                         material: &Handle<StandardMaterial>,
                         sign: Sign,
                         place: Transform,
                         motion: Option<Motion>| {
            let mut e = commands.spawn((
                ChildOf(root),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Shown { ward, sign },
                motion.map_or(place, |m| m.pose(0.)),
                hidden,
            ));
            if let Some(motion) = motion {
                e.insert(motion);
            }
        };
        for step in [2, 3] {
            for (batch, rotation) in [
                (skyline::wrong_lights(id, false, step), Quat::IDENTITY),
                (
                    skyline::wrong_lights(id, true, step),
                    landmarks::rim_rotation(),
                ),
            ] {
                if let Some(batch) = batch {
                    let place = Transform::from_rotation(rotation);
                    spawn(
                        &meshes.add(batch.mesh()),
                        &wrong,
                        Sign::Wrong(step),
                        place,
                        None,
                    );
                }
            }
        }
        let arc = |radius: f32, phase: f32, pace: f32, lift: f32| Motion::Lane {
            heading: heading(ward),
            radius,
            phase,
            pace,
            lift,
        };
        // Two boulevards cross each ward, with traffic both ways.
        for i in 0..LIFE {
            for (j, radius) in BOULEVARDS.into_iter().enumerate() {
                let way = if (i + j) % 2 == 0 { 1. } else { -1. };
                let phase = i as f32 / LIFE as f32 + 0.07 * j as f32;
                spawn(
                    &cars[(i + j) % cars.len()],
                    &enamel,
                    Sign::Car(i),
                    default(),
                    Some(arc(radius + 0.16 * way, phase, 0.045 * way, 0.)),
                );
            }
        }
        for i in 0..3 {
            // The lamp rides on the roof of the car below it.
            for (mesh, material, lift) in [(&patrol, &enamel, 0.), (&bulb, &police, 0.28)] {
                let motion = arc(BOULEVARDS[0] - 0.16, 0.13 + i as f32 / 3., -0.03, lift);
                spawn(mesh, material, Sign::Patrol(i), default(), Some(motion));
            }
        }
        let (centre, r) = square(ward);
        let spread = if ward == 0 { 0.42 } else { 0.72 };
        for i in 0..2 * LIFE {
            let k = i as f32 / LIFE as f32 - 1.;
            let a = k * spread;
            let motion = Motion::Stroll {
                centre,
                radius: r + 0.1 * (i % 3) as f32,
                from: a - 0.09,
                to: a + 0.16,
                phase: i as f32 * 0.37,
            };
            spawn(
                &coats[i % coats.len()],
                &enamel,
                Sign::Person(i % LIFE),
                default(),
                Some(motion),
            );
        }
        for (i, k) in [-0.35, 0.3, -0.75, 0.72].into_iter().enumerate() {
            let a = k * spread;
            // Half of them wait on the boulevard, where the houses do not hide them.
            let (p, a) = if i % 2 == 1 && ward != 0 {
                let a = heading(ward) + 0.28 * k;
                (radial(a) * (BOULEVARDS[0] - 0.58), a)
            } else {
                (centre + radial(a) * (r + 0.36), a)
            };
            let place = Transform::from_translation(p).with_rotation(Quat::from_rotation_y(a));
            spawn(&van, &enamel, Sign::Van(i), place, None);
            let motion = Motion::Blink {
                at: p + tangent(a) * 0.42 + radial(a) * 0.1 + up(0.3),
                phase: i as f32 * 0.31,
                rate: 0.7,
                lit: 0.07,
            };
            spawn(&bulb, &flash, Sign::Van(i), default(), Some(motion));
        }
        let line = meshes.add(cordon(ward).mesh());
        spawn(&line, &enamel, Sign::Cordon, default(), None);
        let square = [-0.8, -0.3, 0.3, 0.8].map(|a| {
            let a = a * if ward == 0 { 0.6 } else { 1. };
            centre + radial(a) * (r + 0.75) + up(0.55)
        });
        let roads = roadblocks(ward)
            .filter(|(p, _)| !landmarks::reserved(*p, 0.4))
            .map(|(p, _)| p + up(0.7));
        for (i, at) in square.into_iter().chain(roads).enumerate() {
            let motion = Motion::Blink {
                at,
                phase: i as f32 * 0.5,
                rate: 1.1,
                lit: 0.5,
            };
            spawn(&bulb, &police, Sign::Cordon, default(), Some(motion));
        }
    }
    let pin = meshes.add(pin());
    for ward in WARDS {
        commands.spawn((
            ChildOf(root),
            Name::new("Open case"),
            Pin(ward),
            Mesh3d(pin.clone()),
            MeshMaterial3d(amber.clone()),
            bevy::light::NotShadowCaster,
            Transform::default(),
            hidden,
        ));
    }
}

/// Redress the wards after the campaign changes. During a passing day this waits for the dark.
pub(super) fn dress(
    city: Res<CityLayer>,
    facades: Res<Facades>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut scenery: Query<(&Shown, &mut Visibility)>,
) {
    let moods = WARDS.map(|w| Mood::of(&city.campaign, w));
    for (shown, mut visibility) in &mut scenery {
        visibility.set_if_neq(if moods[shown.ward].shows(shown.sign) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (ward, finish, handle) in &facades.0 {
        let color = faded(*finish, moods[*ward].gloom);
        if materials.get(handle).is_some_and(|m| m.base_color != color)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.base_color = color;
        }
    }
}

/// Stand a marker over each open case, the same size from any distance.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn pins(
    city: Res<CityLayer>,
    title: Option<Res<super::title::Menu>>,
    passing: Option<Res<day::Passing>>,
    flight: Option<Res<Flight>>,
    time: Res<Time>,
    camera: Query<&Transform, (With<Camera3d>, Without<Pin>)>,
    roots: Query<&Visibility, (With<CityRoot>, Without<Pin>)>,
    mut pins: Query<(&Pin, &mut Transform, &mut Visibility)>,
) {
    let Ok(eye) = camera.single().map(|c| c.translation - ORIGIN) else {
        return;
    };
    let away = title.is_some() || !roots.iter().any(|v| *v != Visibility::Hidden);
    for (pin, mut transform, mut visibility) in &mut pins {
        let case = city
            .campaign
            .incident(pin.0)
            .map(|a| a.location.building())
            .filter(|b| !away && day::shown(passing.as_deref(), flight.as_deref(), *b));
        visibility.set_if_neq(if case.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let Some(building) = case else { continue };
        let site = address(building);
        // Cases below the Rim still get their marker above the street.
        let base = site.target().with_y(landmarks::crown(building));
        let size = (eye.distance(base) / 30.).clamp(0.12, 2.6);
        let t = time.elapsed_secs();
        *transform = Transform::from_translation(base + up(0.09 * size * (t * 2.2).sin().abs()))
            .with_rotation(Quat::from_rotation_y(t * 0.9))
            .with_scale(Vec3::splat(size));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::skyline::{homes, towers};

    fn calm() -> Mood {
        Mood {
            gloom: 0,
            vans: 0,
            patrols: 0,
            cordon: false,
        }
    }

    #[test]
    fn a_new_campaign_has_four_healthy_wards() {
        let (c, _) = Campaign::prototype();
        for d in c.districts() {
            assert_eq!(Mood::of(&c, d.id), calm());
        }
        assert_eq!(c.districts().len(), WARDS.len());
    }

    #[test]
    fn ignored_cases_empty_a_ward_step_by_step() {
        let (mut c, _) = Campaign::prototype();
        let mut seen = [false; 4];
        for _ in 0..80 {
            for d in WARDS {
                let gloom = Mood::of(&c, d).gloom;
                let spread = c.conditions(d).spread;
                assert_eq!(gloom >= 1, spread >= INFILTRATED);
                assert_eq!(gloom >= 2, spread >= FLOODED);
                assert_eq!(gloom >= 3, spread >= OUTBREAK);
                seen[gloom] = true;
            }
            c.wait().expect("no mission is under way");
        }
        assert_eq!(seen, [true; 4]);
        let life: Vec<_> = (0..4)
            .map(|gloom| Mood { gloom, ..calm() }.life())
            .collect();
        assert!(life.is_sorted_by(|a, b| a > b), "{life:?}");
        assert_eq!(life[3], 0);
    }

    #[test]
    fn heat_brings_the_press_then_patrols_and_an_inquiry_closes_the_ward() {
        let signs = |heat, closed| {
            let m = Mood::read(0, heat, 8, closed);
            (m.vans, m.patrols, m.cordon)
        };
        assert_eq!(signs(7, false), (0, 0, false));
        assert_eq!(signs(8, false), (2, 1, false));
        assert_eq!(signs(EXPOSE_AT, false), (4, 3, false));
        // The barriers stay up until the inquiry ends, even once the press has gone.
        assert_eq!(signs(7, true), (0, 3, true));
    }

    #[test]
    fn a_cordon_clears_the_square_and_the_boulevards() {
        let closed = Mood {
            cordon: true,
            ..calm()
        };
        assert!(closed.shows(Sign::Cordon));
        assert!(!closed.shows(Sign::Person(0)));
        assert!(!closed.shows(Sign::Car(0)));
        assert!(calm().shows(Sign::Car(0)) && calm().shows(Sign::Person(0)));
        assert!(!calm().shows(Sign::Cordon));
    }

    #[test]
    fn every_ward_has_houses_to_fade() {
        for ward in WARDS {
            let finishes: Vec<_> = homes(ward).surfaces().map(|(f, _)| f).collect();
            assert!(finishes.contains(&Finish::Windows));
        }
        assert!(WARDS.iter().any(|w| towers(*w).surfaces().count() > 0));
    }
}
