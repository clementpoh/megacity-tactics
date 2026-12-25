//! Headquarters outside the Hub. Reserve their sites before filling the
//! surrounding rings with housing. These are places, not new mission districts.
use super::{
    geometry::*,
    skyline::{BASIN, FARM, angles, arcade, dome},
    texture::Finish,
};
use bevy::prelude::*;
use sim::sites::Building;
use std::f32::consts::PI;

const PAX: Vec3 = Vec3::new(-17.1, 0., -4.9);
pub(super) const BANDS: [f32; 3] = [2.47, 4.89, 7.31];
pub(super) const PANORAMA: Vec3 = Vec3::new(19.82, 0., -5.36);
pub(super) const PALACE: Vec3 = Vec3::new(BASIN.x, 0., BASIN.z - 4.12);
pub(super) const HOUSE: Vec3 = Vec3::new(FARM.x, 0., FARM.z - 3.70);
const BRONZE: Paint = BRASS.tint(0xae6d32);

pub(super) fn reserved(p: Vec3, margin: f32) -> bool {
    [(PAX, 3.96), (PANORAMA, 2.35), (PALACE, 3.38), (HOUSE, 3.32)]
        .into_iter()
        .any(|(site, r)| p.distance(site) < r + margin)
}

pub(super) fn water_palace(m: &mut Batch) {
    let v = Vec3::new;
    let p = PALACE;
    m.block(p + up(1.48), v(5.35, 2.96, 2.09), 0., STONE);
    m.block(p + up(3.), v(5.55, 0.16, 2.21), 0., IVORY);
    arcade(m, p + up(3.08), 1.32, 1.25, 18);
    dome(m, p + up(4.47), 1.32);
    for s in [-1., 1.] {
        let wing = p + v(2.17 * s, 0., 0.16);
        arcade(m, wing, 0.77, 3.41, 12);
        dome(m, wing + up(3.55), 0.77);
        let start = wing + v(0., 0., 0.74);
        for j in 0..4 {
            let pier = start + Vec3::Z * (j as f32 * 1.12);
            m.block(pier + up(1.28), v(0.36, 2.52, 0.27), 0., IVORY);
            m.block(pier + up(1.92), v(0.47, 0.13, 0.43), 0., STONE);
            if j < 3 {
                let point = |k: usize| {
                    let a = PI * k as f32 / 8.;
                    pier + v(0., 1.99 + 0.43 * a.sin(), 0.56 - 0.56 * a.cos())
                };
                for k in 0..8 {
                    m.beam(point(k), point(k + 1), 0.19, STONE);
                }
            }
        }
        let span = start + v(0., 2.55, 1.68);
        m.block(span, v(0.60, 0.20, 3.42), 0., STONE);
        m.block(span + up(0.11), v(0.39, 0.08, 3.48), 0., WATER);
        for x in [-0.25, 0.25] {
            m.block(span + v(x, 0.14, 0.), v(0.11, 0.17, 3.48), 0., IVORY);
        }
        m.block(span + v(0., -0.72, 1.79), v(0.39, 1.77, 0.13), 0., WATER);
        m.disk(span + v(0., -1.43, 1.83), 0.31, 0.046, SUN.tint(0xcaffff));
    }
    // Wide spillways down the palace steps into the fountain basin.
    for j in 0..3 {
        let step = p + v(0., 2.98 - j as f32 * 0.57, 1.31 + j as f32 * 0.64);
        m.block(step - up(0.93), v(2.27, 1.83, 0.69), 0., STONE);
        m.block(step, v(2.11, 0.084, 0.68), 0., WATER);
        m.block(step + v(0., -0.28, 0.35), v(2.11, 0.62, 0.1), 0., WATER);
        m.block(
            step + v(0., -0.51, 0.424),
            v(2.07, 0.047, 0.07),
            0.,
            SUN.tint(0xccffff),
        );
        for s in [-1., 1.] {
            m.block(step + v(s * 1.14, 0., 0.), v(0.16, 0.28, 0.74), 0., IVORY);
        }
    }
}

pub(super) fn glasshouse(m: &mut Batch) {
    let v = Vec3::new;
    let p = HOUSE;
    m.block(p + up(1.39), v(4.90, 2.78, 3.03), 0., STONE);
    m.block(p + up(2.76), v(5.13, 0.16, 3.21), 0., IVORY);
    m.block(p + up(2.86), v(5.04, 0.09, 3.13), 0., JADE);
    for i in -5_i32..=5 {
        let sill = p + v(i as f32 * 0.44, 2.81, 1.59);
        m.block(sill - up(0.39), v(0.27, 0.52, 0.04), 0., GLASS);
        let h = 0.15 + (i.abs() % 3) as f32 * 0.16;
        m.drum(
            sill - up(h),
            0.066,
            0.28,
            h + 0.14,
            7,
            if i % 2 == 0 { JADE } else { GRASS },
        );
    }
    // A continuous barrel vault. The panes reflect more light at the ridge.
    let spring = p + up(3.84);
    let arc = |j: usize| {
        let a = j as f32 * PI / 16.;
        v(0., a.sin() * 1.44, a.cos() * 1.44)
    };
    let half = Vec3::X * 2.28;
    m.block(
        spring - up(0.47),
        v(4.54, 0.96, 2.86),
        0.,
        GLASS.tint(0x479e89),
    );
    for j in 0..16 {
        let a = arc(j);
        let b = arc(j + 1);
        m.quad(
            [
                spring + a - half,
                spring + a + half,
                spring + b + half,
                spring + b - half,
            ],
            GLASS.tint(0x72c6ba),
        );
        for sign in [-1., 1.] {
            let end = spring + half * sign;
            let mut face = [end + a, end + b, end, end];
            if sign > 0. {
                face.reverse();
            }
            m.quad(face, GLASS.tint(0x74b5a0));
        }
        if j % 3 == 1 {
            m.beam(spring + a - half, spring + a + half, 0.035, BRONZE);
        }
    }
    for i in -4..=4 {
        let rib = spring + half * (i as f32 / 4.);
        for j in 0..16 {
            m.beam(rib + arc(j), rib + arc(j + 1), 0.072, BRONZE);
        }
        for sign in [-1., 1.] {
            m.block(
                rib + v(0., -0.47, 1.44 * sign),
                v(0.09, 0.98, 0.1),
                0.,
                BRONZE,
            );
        }
    }
    for sign in [-1., 1.] {
        let end = spring + half * sign;
        for j in -3..=3 {
            let z = j as f32 * 0.36;
            let h = (1.44_f32.powi(2) - z * z).sqrt();
            m.beam(end + v(0., -0.95, z), end + v(0., h, z), 0.053, BRONZE);
        }
        // Carry the planting and windows around the exposed end walls.
        for i in -3_i32..=3 {
            let ledge = p + v(sign * 2.46, 2.76, i as f32 * 0.42);
            m.block(ledge - up(1.23), v(0.06, 1.86, 0.29), 0., GLASS);
            m.block(ledge - up(2.19), v(0.17, 0.09, 0.36), 0., IVORY);
            let drop = 0.28 + 0.23 * (i * i % 5) as f32;
            m.drum(ledge - up(drop), 0.048, 0.26, drop + 0.18, 7, JADE);
            m.tree(ledge + up(0.11), 0.57, i.unsigned_abs() as usize + 1);
        }
    }
}

pub(super) fn corporate(m: &mut Batch) {
    let v = Vec3::new;
    // Pax Mutual. Two chamfered shoulders flank a deep, narrow lobby.
    let p = PAX;
    m.block(p + up(0.27), v(6.58, 0.54, 4.38), 0., STONE);
    m.block(p + v(0., 1.94, -0.34), v(3.2, 2.86, 2.81), 0., STONE);
    m.block(
        p + v(0., 1.65, 1.12),
        v(1.58, 2.29, 0.14),
        0.,
        GLASS.tint(0x193847),
    );
    m.block(p + v(0., 1.05, 1.21), v(0.77, 1.05, 0.07), 0., BRASS);
    for i in 0..8 {
        let t = i as f32;
        m.block(
            p + v(0., 0.135 + t * 0.065, 3.26 - t * 0.17),
            v(2.31 - t * 0.092, 0.105, 0.19),
            0.,
            IVORY,
        );
    }
    let section = |y: f32, w: f32, d: f32, sign: f32| {
        let mid = p + v(1.82 * sign, y, 0.);
        [
            (-w + 0.31, d),
            (w - 0.31, d),
            (w, d - 0.31),
            (w, -d + 0.31),
            (w - 0.31, -d),
            (-w + 0.31, -d),
            (-w, -d + 0.31),
            (-w, d - 0.31),
        ]
        .map(|(x, z)| mid + v(x, 0., z))
    };
    for sign in [-1., 1.] {
        let mut prev = section(0.54, 1.39, 2.1, sign);
        for (y, w, d, c) in [
            (0.92, 1.39, 2.1, STONE),
            (1.12, 1.32, 2., GLASS),
            (2.74, 0.99, 1.44, IVORY),
            (2.99, 0.93, 1.35, GLASS),
            (3.42, 0.81, 1.25, STONE),
        ] {
            let next = section(y, w, d, sign);
            for i in 0..8 {
                let j = (i + 1) % 8;
                m.quad([prev[i], prev[j], next[j], next[i]], c);
            }
            prev = next;
        }
        let mid = p + v(sign * 1.82, 3.42, 0.);
        for i in 0..8 {
            m.quad([prev[i], prev[(i + 1) % 8], mid, mid], IVORY);
        }
        m.beam(
            p + v(sign * 0.86, 0.54, 2.19),
            p + v(sign * 1.02, 3.58, 1.04),
            0.35,
            STONE,
        );
        for i in 0..5 {
            m.tree(p + v(sign * (1.38 + i as f32 * 0.43), 0.13, 2.51), 0.62, i);
        }
    }
    m.block(p + up(3.49), v(2.37, 0.26, 2.37), 0., IVORY);
    m.block(p + up(3.69), v(1.79, 0.16, 1.88), 0., GLASS);

    panorama(m);
}

fn panorama(m: &mut Batch) {
    // Panorama's three studios have continuous luminous ribbon displays.
    let p = PANORAMA;
    arcade(m, p + up(0.08), 1.56, 0.84, 16);
    m.drum(p + up(1.06), 0.82, 0.27, 1.09, 16, STONE);
    m.drum(p + up(2.15), 0.31, 0.185, 5.84, 16, GLASS);
    for (_, a) in angles(6) {
        m.beam(
            p + up(1.12) + radial(a) * 0.78,
            p + up(2.55) + radial(a) * 0.38,
            0.111,
            BRASS,
        );
        m.beam(
            p + up(2.55) + radial(a) * 0.38,
            p + up(8.14) + radial(a) * 0.22,
            0.074,
            BRASS,
        );
    }
    for h in BANDS {
        let deck = p + up(h);
        m.drum(deck, 0.36, 1.19, 0.36, 24, COPPER);
        m.disk(deck + up(0.36), 1.29, 0.076, BRASS);
        m.disk(deck + up(0.436), 1.22, 0.31, GLASS.tint(0x153547));
        m.disk(deck + up(0.746), 1.29, 0.062, BRONZE);
        m.drum(deck + up(0.808), 1.20, 0.46, 0.13, 24, COPPER);
        m.disk(deck + up(0.938), 0.48, 0.065, BRASS);
    }
    m.drum(p + up(8.25), 0.16, 0.034, 1.28, 8, BRONZE);
    for i in 0..4 {
        let t = i as f32;
        m.disk(p + up(8.4 + t * 0.22), 0.28 - t * 0.05, 0.045, BRASS);
    }
    m.disk(p + up(9.53), 0.07, 0.124, LIGHT);
}

// Turn the outer ring so the cathedral and the crown have separate silhouettes.
pub(super) fn rim_rotation() -> Quat {
    Quat::from_rotation_y(0.28)
}

const RIM: Vec3 = Vec3::new(0., 0., -52.);
const CONCRETE: Paint = SHADE.tint(0x83756a);
const IRON: Paint = BRASS.tint(0x473938);

pub(super) fn rim_section(m: &mut Batch) {
    let v = Vec3::new;
    // Leave an open service court in the paving in front of the halls.
    // The garden city ends at the wall, inside the 62-unit ground plane.
    for (x, z, w, d) in [
        (0., 9.5, 124., 105.),
        (0., -57., 124., 10.),
        (-34.5, -47.5, 55., 9.),
        (34.5, -47.5, 55., 9.),
    ] {
        m.block(
            v(x, -0.43, z),
            v(w, 0.84, d),
            0.,
            Paint(Finish::Paving, 0x778b77),
        );
    }
    skyward(m);
    caisson(m);
}

fn skyward(m: &mut Batch) {
    let v = Vec3::new;
    let p = RIM;
    // Skyward. Sweep the nave's ribs up the curve of the Canopy wall.
    m.block(p + v(0., 0.24, -2.61), v(14., 0.5, 5.22), 0., IVORY);
    for i in -7_i32..=7 {
        let k = i as f32 / 7.;
        let base = p + v(k * 5.67, 0.49, -5.44 + 0.31 * k * k);
        let point = |j: usize| {
            let a = j as f32 * PI / 24.;
            base + v(
                k * 1.84 * (1. - a.cos()),
                (9.57 - 3.4 * k * k) * a.sin(),
                (7.7 - 2. * k * k) * (1. - a.cos()),
            )
        };
        m.drum(base, 0.48, 0.29, 1.21, 8, BRASS);
        for j in 0..12 {
            m.beam(point(j), point(j + 1), 0.33, IVORY);
            m.beam(
                point(j) + Vec3::Z * 0.19,
                point(j + 1) + Vec3::Z * 0.19,
                0.076,
                BRASS,
            );
        }
        m.disk(point(12), 0.18, 0.13, LIGHT);
    }
    for s in [-1., 1.] {
        for j in 0..7 {
            m.block(
                p + v(s * 2.97, 0.65 + j as f32 * 0.07, -3.37 + j as f32 * 0.46),
                v(4.52, 0.31 + j as f32 * 0.14, 0.43),
                0.,
                STONE,
            );
        }
    }
    m.drum(p + v(0., 0.46, -3.97), 0.8, 0.39, 1.24, 12, BRASS);
    m.disk(p + v(0., 1.7, -3.97), 0.42, 0.16, LIGHT);
    for sign in [-1., 1.] {
        let aisle = p + v(sign * 5.93, 0., -2.55);
        m.block(aisle + up(0.67), v(0.77, 0.4, 4.45), 0., JADE);
        for j in 0..5 {
            m.tree(aisle + v(0., 0.85, 1.75 - 0.89 * j as f32), 1.41, 4);
        }
        for j in 0..7 {
            let step = p + v(sign * 2.97, 0.84 + j as f32 * 0.14, -3.37 + j as f32 * 0.46);
            m.block(step, v(4.56, 0.065, 0.38), 0., BRONZE);
        }
    }
}

const HALL: Vec3 = Vec3::new(RIM.x, -6.2, RIM.z);
const SPANS: [f32; 3] = [-8.8, -4.6, -0.42];
const BAY: f32 = 4.44;

pub(super) fn hall_lights(commands: &mut Commands, root: Entity) {
    for x in [-BAY, 0., BAY] {
        for z in SPANS {
            commands.spawn((
                ChildOf(root),
                Name::new("Caisson work light"),
                PointLight {
                    intensity: 165_000.,
                    range: 6.2,
                    color: Color::srgb(1., 0.63, 0.28),
                    ..default()
                },
                Transform::from_translation(rim_rotation() * (HALL + Vec3::new(x, 3.88, z))),
            ));
        }
    }
}

fn caisson(m: &mut Batch) {
    let v = Vec3::new;
    let p = HALL;
    m.block(p + v(0., -0.12, -1.), v(15., 0.25, 21.), 0., CONCRETE);
    m.block(p + v(0., 3., -10.), v(14., 6.1, 0.45), 0., IRON);
    m.block(p + v(0., 3., 9.), v(14., 6.1, 0.45), 0., CONCRETE);
    for sign in [-1., 1.] {
        m.block(p + v(sign * 7., 3., -0.5), v(0.32, 6., 19.), 0., CONCRETE);
        for i in 0..18 {
            let h = (i + 1) as f32 * 0.172;
            m.block(
                p + v(sign * 5.7, h, 2.92 + i as f32 * 0.342),
                v(1.55, 2. * h, 0.35),
                0.,
                CONCRETE,
            );
        }
        for y in [1.14, 3.74, 4.07] {
            m.beam(
                p + v(sign * 6.63, y, -9.9),
                p + v(sign * 6.63, y, 8.7),
                0.21,
                BRONZE,
            );
        }
    }
    // Repeated piers, haunches and galleries carry the street overhead.
    for z in SPANS {
        let span = p + Vec3::Z * z;
        m.block(span + up(5.16), v(14., 0.48, 0.71), 0., CONCRETE);
        for i in 0..4 {
            let pier = span + Vec3::X * ((i as f32 - 1.5) * BAY);
            m.block(pier + up(2.51), v(0.48, 5.02, 0.67), 0., CONCRETE);
            m.block(pier + up(0.39), v(0.79, 0.77, 0.97), 0., IRON);
            for h in [0.77, 3.65, 3.83] {
                m.block(pier + up(h), v(0.63, 0.09, 0.81), 0., BRONZE);
            }
            for sign in [-1., 1.] {
                m.beam(
                    pier + up(3.52),
                    pier + v(sign * 1.52, 5.11, 0.),
                    0.40,
                    CONCRETE,
                );
            }
            if i < 3 {
                let lamp = pier + v(BAY * 0.5, 4.23, 0.);
                m.disk(lamp, 0.16, 0.28, LIGHT);
                m.drum(lamp + up(0.28), 0.33, 0.085, 0.25, 8, IRON);
                m.disk(lamp + up(0.53), 0.04, 0.27, IRON);
            }
        }
    }
    for z in [-8., -3.5] {
        m.block(p + v(0., 2.52, z), v(14., 0.28, 0.94), 0., IRON);
        for i in -10..=10 {
            m.block(
                p + v(i as f32 * 0.66, 2.96, z + 0.41),
                v(0.054, 0.64, 0.054),
                0.,
                BRONZE,
            );
        }
        m.block(p + v(0., 3.27, z + 0.41), v(14., 0.062, 0.062), 0., BRASS);
    }
    // A raised speaking platform at the far end of the main aisle.
    for i in 0..4 {
        let t = i as f32;
        m.block(
            p + v(0., t * 0.14, -7.8),
            v(4.4 - t * 0.28, 0.24, 3.4 - t * 0.35),
            0.,
            CONCRETE,
        );
    }
    m.block(p + v(0., 0.96, -7.25), v(0.79, 0.86, 0.53), 0., BRONZE);
    m.block(p + v(0., 1.4, -7.25), v(1., 0.1, 0.69), 0., IRON);
    // Timber benches and a brass-edged centre aisle on the assembly floor.
    for s in [-1., 1.] {
        m.block(
            p + v(s * 0.474, 0.016, 1.),
            v(0.052, 0.025, 12.),
            0.,
            BRONZE,
        );
        for i in 0..10 {
            let seat = p + v(s * 1.12, 0., i as f32 * 0.74 - 4.8);
            for x in [-0.42, 0.42] {
                m.block(seat + v(x, 0.18, 0.), v(0.09, 0.36, 0.32), 0., IRON);
            }
            m.block(seat + up(0.38), v(1.15, 0.075, 0.38), 0., BRONZE);
            m.block(seat + v(0., 0.51, 0.18), v(1.15, 0.32, 0.055), 0., BRONZE);
        }
    }
}

/// Resolve a simulation address to a view of its actual city mesh.
/// The height a marker needs to clear the top of a property.
pub(super) fn crown(building: Building) -> f32 {
    match building {
        Building::Senate | Building::Reserve => 5.3,
        Building::Wellspring => 9.4,
        Building::Palace => 6.3,
        Building::Amarant => 4.9,
        Building::Pax => 3.9,
        Building::Panorama => 9.8,
        Building::Skyward => 7.,
        Building::Caisson => 0.6,
        Building::Plaza | Building::Office => 3.,
        Building::Market => 3.5,
        Building::Street(lot) => super::skyline::roof(lot),
    }
}

pub(super) fn address(building: Building) -> Landmark {
    match building {
        Building::Street(lot) => {
            let (p, a, h) = super::skyline::address(lot);
            Landmark {
                focus: p + up(h * 0.55),
                offset: if lot.outer() {
                    -radial(a) * 3.65 + up(3.8 + h * 0.65)
                } else {
                    radial(a) * 2.3 + up(2.4 + h * 0.6)
                },
                on_rim: lot.outer(),
            }
        }
        Building::Plaza | Building::Office => Landmark {
            focus: up(3.8),
            offset: Vec3::new(0., 5.8, 13.),
            on_rim: false,
        },
        Building::Market => Landmark {
            focus: super::skyline::LANDMARKS[3],
            offset: Vec3::new(2., 4.7, 8.3),
            on_rim: false,
        },
        _ => {
            SITES[Building::LANDMARKS
                .iter()
                .position(|b| *b == building)
                .expect("landmark camera")]
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Landmark {
    focus: Vec3,
    offset: Vec3,
    on_rim: bool,
}

impl Landmark {
    pub fn target(&self) -> Vec3 {
        if self.on_rim {
            rim_rotation() * self.focus
        } else {
            self.focus
        }
    }
    pub fn camera(&self, size: Vec2) -> Transform {
        // Stay inside the undercity court even for narrow windows.
        let scale = if self.focus.y < 0. {
            1.
        } else {
            (1.26 * size.y / size.x.max(1.)).clamp(1., 1.45)
        };
        let rotation = if self.on_rim {
            rim_rotation()
        } else {
            Quat::IDENTITY
        };
        Transform::from_translation(rotation * (self.focus + self.offset * scale))
            .looking_at(rotation * self.focus, Vec3::Y)
    }
}

pub(super) const SITES: [Landmark; 9] = {
    use super::hub::{RESERVE, SENATE, WELLSPRING};
    const fn site(base: Vec3, height: f32, offset: Vec3) -> Landmark {
        Landmark {
            focus: Vec3::new(base.x, base.y + height, base.z),
            offset,
            on_rim: false,
        }
    }
    [
        site(SENATE, 1.03, Vec3::new(-2.15, 2.41, 5.26)),
        site(WELLSPRING, 4.22, Vec3::new(0., 4.25, 11.99)),
        site(RESERVE, 1.31, Vec3::new(2.85, 2.63, 6.36)),
        site(PALACE, 2.07, Vec3::new(-3.30, 5.47, 12.16)),
        site(HOUSE, 2.13, Vec3::new(5.42, 4.47, 9.49)),
        site(PAX, 1.48, Vec3::new(-4.44, 4.27, 9.55)),
        site(PANORAMA, 4.6, Vec3::new(3.61, 3.25, 15.65)),
        Landmark {
            on_rim: true,
            ..site(RIM, 5.1, Vec3::new(-6.1, 3.44, 16.32))
        },
        Landmark {
            on_rim: true,
            ..site(RIM, -4.12, Vec3::new(-0.74, 1.51, 8.49))
        },
    ]
};
