//! Daymark, from the ring wall down to individual rooftop gardens.
use super::{geometry::*, landmarks, texture::Finish};
use bevy::prelude::*;
use sim::{
    heat::DistrictId,
    sites::{Building, Lot, RINGS, lots},
};
use std::f32::consts::{PI, TAU};

pub(super) const BASIN: Vec3 = Vec3::new(-10.4, 0., 2.1);
pub(super) const FARM: Vec3 = Vec3::new(10.5, 0., 1.6);
pub(super) const MARKET: Vec3 = Vec3::new(0., 0., 10.9);
pub(super) const TRANSIT: f32 = 7.35;
pub(super) const TRACK_Y: f32 = 1.54;
pub(super) const LANDMARKS: [Vec3; 4] = [
    Vec3::new(0., 7.9, 0.),
    Vec3::new(BASIN.x, 1.85, BASIN.z),
    Vec3::new(FARM.x, 2.9, FARM.z),
    Vec3::new(0., 1.62, MARKET.z),
];

pub(super) fn angles(n: usize) -> impl Iterator<Item = (usize, f32)> {
    (0..n).map(move |i| (i, TAU * i as f32 / n as f32))
}

// Repeated recessed arches on the face of a round terrace.
pub(super) fn arcade(m: &mut Batch, p: Vec3, r: f32, h: f32, n: usize) {
    let step = TAU * r / n as f32;
    m.disk(p, r, h, STONE);
    for (_, a) in angles(n) {
        let z = radial(a);
        let mid = p + z * (r + 0.006);
        let w = step * 0.325;
        let y = up(h * 0.56);
        let x = tangent(a);
        m.quad(
            [mid - x * w, mid + x * w, mid + x * w + y, mid - x * w + y],
            GLASS,
        );
        for j in 0..6 {
            let point = |k: f32| {
                mid + y + x * (w * (k * PI / 6.).cos()) + up(h * 0.26 * (k * PI / 6.).sin())
            };
            m.quad(
                [point(j as f32), point(j as f32 + 1.), mid + y, mid + y],
                GLASS,
            );
        }
        m.block(
            mid + x * (step * 0.5) + up(h * 0.48),
            Vec3::new(step * 0.13, h, 0.14),
            a,
            IVORY,
        );
    }
    m.disk(p + up(h), r + 0.105, 0.095, IVORY);
    m.disk(p + up(h + 0.095), r, 0.052, GRASS);
}

pub(super) fn dome(m: &mut Batch, p: Vec3, r: f32) {
    m.disk(p, r, 0.13, BRASS);
    let mut y = 0.13;
    for j in 0..7 {
        let a = j as f32 * PI / 14.;
        let b = a + PI / 14.;
        let h = (b.sin() - a.sin()) * r * 0.85;
        m.band(
            p + up(y),
            r * a.cos(),
            (r * b.cos()).max(0.01),
            h,
            32,
            if j == 0 {
                COPPER.tint(0x21595c)
            } else {
                COPPER
            },
        );
        // Gilded battens meet at the finial.
        if r > 0.65 {
            for (_, angle) in angles(8) {
                let width = tangent(angle) * 0.018;
                let lo = p + up(y + 0.007) + radial(angle) * (r * a.cos() + 0.008);
                let hi = p + up(y + h + 0.007) + radial(angle) * (r * b.cos() + 0.008);
                m.quad([lo - width, lo + width, hi + width, hi - width], BRASS);
            }
        }
        y += h;
    }
    m.drum(p + up(y - 0.05), 0.085, 0.018, 0.42, 10, BRASS);
}

fn tower(m: &mut Batch, p: Vec3, r: f32, h: f32) {
    let n = 12;
    m.drum(p, r, r * 0.72, h * 0.74, n, GLASS);
    for (_, a) in angles(n) {
        let x = tangent(a) * r * 0.123;
        let base = p + radial(a) * r * 1.04;
        let tip = p + radial(a) * r * 0.72 + up(h * 0.76);
        m.quad([base - x, base + x, tip + x * 0.52, tip - x * 0.52], STONE);
    }
    for k in [0.11, 0.16, 0.41, 0.65, 0.729] {
        let radius = r * (1.055 - 0.38 * k);
        m.drum(
            p + up(k * h),
            radius,
            radius * 0.99,
            0.07,
            n,
            if k == 0.65 { BRASS } else { STONE },
        );
    }
    m.drum(p + up(h * 0.735), r * 0.77, r * 0.58, h * 0.1, n, IVORY);
    m.drum(p + up(h * 0.835), r * 0.58, r * 0.27, h * 0.095, n, BRASS);
    m.drum(p + up(h * 0.93), r * 0.27, 0.016, h * 0.15, n, IVORY);
}

// A building follows the tangent of its district's boulevard.
// Roof tiles are visible well before individual awnings at city scale.
fn roof_tile(id: DistrictId) -> Paint {
    match id.0 {
        1 => COPPER.tint(0x318fa8),
        2 => COPPER.tint(0x56966a),
        3 => CLAY.tint(0xe35738),
        _ => COPPER,
    }
}

fn residence(m: &mut Batch, p: Vec3, a: f32, w: f32, h: f32, seed: usize, tile: Paint) {
    let v = Vec3::new;
    let d = w * 0.76;
    let wall = [
        STONE,
        STONE.tint(0xe7d6b7),
        STONE.tint(0xe7be91),
        IVORY,
        STONE.tint(0xdeb887),
    ][seed % 5];
    m.block(p + up(h * 0.5), v(w, h, d), a, wall);
    let floors = (h / 0.53).clamp(1., 6.) as usize;
    for j in 0..floors {
        let level = p + up(h * (j as f32 + 0.54) / floors as f32);
        m.block(level, v(w + 0.025, 0.2, d + 0.025), a, GLASS);
    }
    for i in [-0.43, -0.2, 0.2, 0.43] {
        m.block(
            p + tangent(a) * w * i + up(h * 0.5),
            v(w * 0.064, h, d + 0.055),
            a,
            wall,
        );
    }
    // A shaded shopfront and a projecting transom on the outer boulevard.
    let door = p + radial(a) * (d * 0.5 + 0.04);
    let awning = [0xd35f3f, 0x387c78, 0xd39d47, 0xffe0ab][seed % 4];
    m.block(door + up(0.23), v(0.41, 0.46, 0.08), a, GLASS);
    m.block(
        door + up(0.49) + radial(a) * 0.05,
        v(0.56, 0.065, 0.24),
        a,
        Paint(Finish::Canvas, awning),
    );
    m.block(p + up(h), v(w + 0.12, 0.105, d + 0.13), a, tile);
    let roof = p + up(h + 0.055);
    m.block(
        roof,
        v(w * 0.91, 0.075, d * 0.91),
        a,
        if seed.is_multiple_of(5) { tile } else { GRASS },
    );
    if !seed.is_multiple_of(5) {
        for j in 0..4 {
            let offset = tangent(a) * w * ((seed + 3 * j) % 11) as f32 * 0.075;
            let edge = roof + radial(a) * (d * 0.5 + 0.06) + offset - tangent(a) * w * 0.38;
            let fall = 0.14 + 0.066 * ((seed + j) % 4) as f32;
            m.drum(
                edge - up(fall),
                0.04,
                0.14,
                fall + 0.055,
                6,
                if j % 2 == 0 { GRASS } else { JADE },
            );
        }
    }
    if seed.is_multiple_of(3) {
        // Roof gardens on alternating sides, sheltered by a striped pergola.
        let terrace = roof + tangent(a) * 0.33;
        m.tree(roof - tangent(a) * 0.32, 0.72, seed);
        let canvas = if seed.is_multiple_of(2) {
            0xe35c41
        } else {
            0x168d85
        };
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                let post = terrace + tangent(a) * side * 0.235 + radial(a) * end * 0.32;
                m.block(post + up(0.21), v(0.038, 0.42, 0.038), a, IVORY);
            }
        }
        for slat in -2..=2 {
            let color = if slat % 2 == 0 { canvas } else { 0xffefcc };
            m.block(
                terrace + up(0.435) + tangent(a) * slat as f32 * 0.13,
                v(0.131, 0.045, 0.83),
                a,
                Paint(Finish::Canvas, color),
            );
        }
    } else {
        m.block(roof + up(0.095), v(w * 0.38, 0.21, d * 0.52), a, STONE);
        m.block(roof + up(0.203), v(w * 0.31, 0.03, d * 0.42), a, GLASS);
        m.block(roof + up(0.224), v(0.033, 0.025, d * 0.43), a, BRASS);
    }
}

fn gardens(m: &mut Batch) {
    let v = Vec3::new;
    // Waterworks: stepped basins, spillways and paired intake towers.
    arcade(m, BASIN, 3.72, 0.55, 38);
    for (i, r) in [3.52, 2.3, 1.31].into_iter().enumerate() {
        let p = BASIN + up(0.69 + i as f32 * 0.24);
        m.disk(p, r, 0.13, STONE);
        m.disk(p + up(0.13), r - 0.11, 0.04, WATER);
        m.ring(p + up(0.135), r - 0.05, 0.098, 0.1, IVORY);
        for (_, a) in angles(12) {
            // Short curtains of water spill over the lip onto the tier below.
            if i > 0 {
                let lip = p + radial(a) * (r + 0.066);
                m.block(lip + up(0.078), v(0.26, 0.34, 0.09), a, SUN.tint(0x6adbd6));
                m.drum(lip - up(0.075), 0.2, 0.11, 0.04, 9, SUN.tint(0xbaf3e2));
            }
            m.block(
                p + radial(a) * r + up(0.138),
                v(0.22, 0.21, 0.078),
                a,
                SUN.tint(0x91e5da),
            );
        }
    }
    landmarks::water_palace(m);
    // The terraces recede uphill, with glazed growing houses at the summit.
    for tier in 0..4 {
        let y = tier as f32;
        let p = FARM + v(0., 0., 2.55 - y * 1.36);
        let h = 0.52 + y * 0.54;
        let w = 5.8 - (y - 2.).abs() * 0.57;
        m.block(p + up(h * 0.5), v(w, h, 1.4), 0., STONE);
        m.block(p + up(h - 0.18), v(w + 0.02, 0.17, 1.425), 0., GLASS);
        for i in -4..=4 {
            m.block(
                p + v(i as f32 * w / 9., h - 0.24, 0.71),
                v(0.105, 0.48, 0.11),
                0.,
                IVORY,
            );
        }
        for i in 0..3 {
            m.block(
                p + v(0., h + 0.068, 0.43 - i as f32 * 0.425),
                v(w - 0.18, 0.142, 0.34),
                0.,
                [GRASS, LIME, JADE][(tier + i) % 3],
            );
        }
        // Flower beds and a narrow stone path through each tier.
        m.block(p + v(0., h + 0.137, 0.), v(0.32, 0.04, 1.39), 0., IVORY);
        for j in -6_i32..=6 {
            if j == 0 {
                continue;
            }
            let bed = p + v(j as f32 * (w - 1.2) / 12., h + 0.13, 0.41);
            let seed = j.unsigned_abs() as usize + tier;
            let bloom = [
                SUN,
                SUN.tint(0xf48351),
                IVORY,
                SUN.tint(0xfcbd75),
                SUN.tint(0xd85e43),
            ][seed % 5];
            m.flower_bed(bed, 0.155, seed, bloom);
        }
        for s in [-1., 1.] {
            m.tree(p + v(s * (w / 2. - 0.2), h, 0.), 0.86, tier);
        }
    }
    landmarks::glasshouse(m);
    // Open bazaar with radial rows of canvas and a covered market hall.
    m.disk(MARKET, 3.15, 0.2, STONE);
    for (i, a) in angles(22) {
        if i % 6 == 0 {
            continue;
        }
        let p = MARKET + radial(a) * 2.64;
        m.block(p + up(0.53), v(0.62, 0.65, 0.91), a, SHADE);
        for j in -2..=2 {
            let c = if j % 2 == 0 {
                [CLAY, BRASS, SUN.tint(0xb64432)][i % 3]
            } else {
                IVORY
            };
            m.block(
                p + up(0.9) + tangent(a) * 0.136 * j as f32,
                v(0.137, 0.125, 1.08),
                a,
                Paint(Finish::Canvas, c.1),
            );
        }
    }
    arcade(m, MARKET + up(0.21), 1.54, 1.15, 18);
    dome(m, MARKET + up(1.49), 1.42);
    m.ring(MARKET + up(1.88), 1.41, 0.07, 0.055, BRASS);
    for (_, a) in angles(18) {
        m.drum(
            MARKET + radial(a) * 1.44 + up(1.47),
            0.04,
            0.015,
            0.36,
            6,
            BRASS,
        );
    }
    tower(m, MARKET + v(-1.64, 0.2, -0.58), 0.34, 2.8);
}

pub(super) fn address(lot: Lot) -> (Vec3, f32, f32) {
    let r = [9.37, 12.92, 16.83, 20.7, 24.58, 29., 34., 40., 47., 54.][lot.ring()];
    let a = TAU * lot.plot() as f32 / f32::from(RINGS[lot.ring()]);
    let p = radial(a) * r;
    if lot.outer() {
        return (p, a, 1.2 + lot.style() as f32 * 0.062);
    }
    let h = (1.03 + 0.023 * lot.style() as f32) * if p.z > 6. { 0.62 } else { 1. };
    (p, a, h)
}

fn ward(id: DistrictId, outer: bool) -> impl Iterator<Item = Lot> {
    lots().filter(move |l| l.outer() == outer && Building::Street(*l).district() == id)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Home {
    Rotunda,
    Tower,
    Block,
}

fn home(lot: Lot) -> Home {
    let (p, ..) = address(lot);
    let seed = lot.style();
    if lot.outer() {
        // Leave a gap behind the Wellspring crown in the overview.
        if seed.is_multiple_of(6) && (landmarks::rim_rotation() * p).x.abs() > 3. {
            return Home::Tower;
        }
    } else if seed.is_multiple_of(8) {
        return Home::Rotunda;
    } else if seed.is_multiple_of(13) && p.x.abs() > 2. {
        return Home::Tower;
    }
    Home::Block
}

/// The height of a lot's roofline, clear of its gardens and finials.
pub(super) fn roof(lot: Lot) -> f32 {
    let (_, _, h) = address(lot);
    match (home(lot), lot.outer()) {
        (Home::Tower, true) => h * 1.55 * 1.08,
        (Home::Tower, false) => h * 1.9 * 1.08,
        (Home::Rotunda, _) => h + 1.3,
        (Home::Block, true) => h + 1.3,
        (Home::Block, false) => h + 0.75,
    }
}

/// The houses inside one ward's boulevards. Each ward is its own batch so it can fade alone.
pub(super) fn homes(id: DistrictId) -> Batch {
    let mut m = Batch::default();
    for lot in ward(id, false) {
        let (p, a, h) = address(lot);
        let seed = lot.style();
        match home(lot) {
            Home::Rotunda => {
                arcade(&mut m, p, 0.88, h, 12);
                dome(&mut m, p + up(h + 0.14), 0.83);
            }
            Home::Tower => tower(&mut m, p, 0.65, h * 1.9),
            Home::Block => {
                residence(&mut m, p, a, 1.58, h, seed, roof_tile(id));
                m.tree(p + radial(a) * 0.89, 0.65, seed);
            }
        }
    }
    m
}

/// The same windows lit on every house in a lost ward, whoever lives there. The first step
/// lights one pane under the eaves of some houses, the second a whole column of all of them.
pub(super) fn wrong_lights(id: DistrictId, outer: bool, step: usize) -> Option<Batch> {
    let mut m = Batch::enamel();
    let mut any = false;
    for lot in ward(id, outer) {
        let some = lot.style().is_multiple_of(3);
        if home(lot) != Home::Block || (step == 2 && !some) {
            continue;
        }
        let (p, a, h) = address(lot);
        let (half, pane) = if outer {
            (Vec2::new(1.06, 1.21), Vec2::new(0.3, 0.27))
        } else {
            (Vec2::new(0.81, 0.62), Vec2::new(0.2, 0.17))
        };
        let floors = (h / 0.53).clamp(1., 6.) as usize;
        for j in 0..floors {
            let top = j + 1 == floors;
            // The second step adds to the first, so leave out what is already lit.
            if (step == 2) != (top && some) {
                continue;
            }
            let y = up(h * (j as f32 + 0.54) / floors as f32);
            for (out, side, reach, across) in [
                (radial(a), tangent(a), half.y, half.x),
                (-radial(a), -tangent(a), half.y, half.x),
                (tangent(a), -radial(a), half.x, half.y),
                (-tangent(a), radial(a), half.x, half.y),
            ] {
                any = true;
                let mid = p + y + out * (reach + 0.02) + side * across * 0.62;
                let (x, z) = (side * pane.x * 0.5, up(pane.y * 0.5));
                m.quad(
                    [mid - x - z, mid + x - z, mid + x + z, mid - x + z],
                    SUN.tint(0xffffff),
                );
            }
        }
    }
    any.then_some(m)
}

pub(super) fn district() -> Batch {
    let mut m = Batch::default();
    m.disk(up(-0.35), 27., 0.41, Paint(Finish::Paving, 0xd8c79e));
    m.ring(up(0.09), 5.39, 0.31, 0.055, IVORY);
    for r in [6.75, 8., 14.84, 18.52, 23.] {
        m.ring(up(0.064), r, 0.71, 0.023, Paint(Finish::Paving, 0x70888a));
        m.ring(up(0.09), r, 0.027, 0.008, IVORY);
    }
    for (i, a) in angles(16) {
        m.block(
            radial(a) * 16. + up(0.101),
            Vec3::new(0.59, 0.027, 19.4),
            a,
            Paint(Finish::Paving, 0xb1ac92),
        );
        for j in 0..5 {
            let p = radial(a) * (15.5 + j as f32 * 0.56) + tangent(a) * 0.46;
            if !landmarks::reserved(p, 0.4) {
                m.tree(p, 0.67, (i + j) * 3);
            }
        }
    }
    for (j, r) in [8.5, 11.26, 14.14, 17.92].into_iter().enumerate() {
        for (i, a) in angles(96) {
            let p = radial(a) * r;
            if i % 6 == 0
                || landmarks::reserved(p, 0.4)
                || [BASIN, FARM, MARKET].iter().any(|&l| l.distance(p) < 4.1)
            {
                continue;
            }
            let height = 0.78 + 0.18 * ((i * 7 + j) % 5) as f32;
            let blossom = ((i / 6 + j * 2) % 5 == 1)
                .then_some(GRASS.tint([0xff977d, 0xffc7aa, 0xed7262][i % 3]));
            m.tree_with_blossom(p, height, i + 13 * j, blossom);
        }
    }
    super::stations::build(&mut m);
    super::hub::build(&mut m);
    gardens(&mut m);
    landmarks::corporate(&mut m);
    // Continuous elevated guideway on fluted piers.
    for (i, a) in angles(32) {
        let p = radial(a) * TRANSIT;
        m.drum(p, 0.155, 0.1, 1.27, 8, STONE);
        m.drum(p + up(1.22), 0.11, 0.25, 0.2, 8, IVORY);
        if i % 4 != 0 {
            m.tree(p + radial(a + 0.19) * 0.44, 0.64, i);
        }
    }
    m.ring(up(1.39), TRANSIT, 0.59, 0.12, IVORY);
    m.ring(up(1.51), TRANSIT, 0.49, 0.032, SHADE.tint(0x31545a));
    m
}

/// One ward's share of the outer crescents, before the Rim's rotation.
pub(super) fn towers(id: DistrictId) -> Batch {
    let mut m = Batch::default();
    for lot in ward(id, true) {
        let (p, a, h) = address(lot);
        let seed = lot.style();
        let i = lot.plot();
        if home(lot) == Home::Tower {
            tower(&mut m, p, 0.93, h * 1.55);
        } else {
            m.block(
                p + up(h * 0.5),
                Vec3::new(2.08, h, 2.34),
                a,
                if i % 2 == 0 { SHADE } else { STONE },
            );
            for k in 1..=3 {
                m.block(
                    p + up(h * k as f32 / 4.),
                    Vec3::new(2.1, 0.26, 2.36),
                    a,
                    GLASS,
                );
            }
            for k in [-0.84, 0., 0.84] {
                m.block(
                    p + up(h * 0.5) + tangent(a) * k,
                    Vec3::new(0.18, h, 2.41),
                    a,
                    STONE,
                );
            }
            m.block(p + up(h), Vec3::new(2.21, 0.15, 2.42), a, roof_tile(id));
            let roof = p + up(h + 0.12);
            if seed.is_multiple_of(3) {
                m.block(roof, Vec3::new(1.75, 0.24, 1.98), a, GRASS);
                for sign in [-1., 1.] {
                    m.tree(roof + up(0.1) + tangent(a) * sign * 0.46, 0.98, seed);
                }
            } else {
                // Setbacks and lantern roofs break up the distant skyline.
                let height = 0.28 + (seed % 5) as f32 * 0.17;
                let lantern = roof_tile(id);
                m.block(
                    roof + up(height * 0.5),
                    Vec3::new(1.54, height, 1.72),
                    a,
                    GLASS,
                );
                m.block(roof + up(height), Vec3::new(1.69, 0.12, 1.85), a, IVORY);
                m.drum(roof + up(height + 0.05), 0.85, 0.49, 0.32, 8, lantern);
                m.drum(roof + up(height + 0.37), 0.5, 0.44, 0.08, 8, BRASS);
            }
        }
    }
    m
}

pub(super) fn rim() -> Batch {
    let mut m = Batch::default();
    landmarks::rim_section(&mut m);
    m.ring(Vec3::ZERO, 59., 2., 11., SHADE);
    // Continuous observation gallery below the Canopy.
    m.ring(up(8.73), 59., 2.1, 1.42, GLASS);
    for (i, a) in angles(84) {
        let p = radial(a) * 57.7;
        if i % 6 == 0 && i != 42 {
            m.drum(p, 1.2, 0.91, 11.3, 10, STONE);
            m.drum(p + up(11.3), 1.16, 0.75, 0.74, 10, BRASS);
        }
        for j in 1..=3 {
            let b = a + j as f32 * TAU / 336.;
            m.block(
                radial(b) * 57.9 + up(9.52),
                Vec3::new(0.19, 1.72, 0.3),
                b,
                IVORY,
            );
        }
    }
    for (i, a) in angles(84) {
        if (41..=43).contains(&i) {
            continue;
        }
        m.block(
            radial(a) * 57.7 + up(5.55),
            Vec3::new(0.9, 11.7, 1.2),
            a,
            STONE,
        );
    }
    for h in [8.5, 10.5, 11.] {
        m.ring(up(h), 59., 3.1, 0.29, IVORY);
    }
    m
}

// Hexagonal glazing curves in from the ring wall. Its self-lit surface
// catches the sun without blocking the directional light below.
pub(super) fn canopy() -> Batch {
    let mut m = Batch::default();
    let pitch = TAU / 44.;
    let radius = 59. * pitch / 3_f32.sqrt();
    for j in 0..10 {
        for (i, a) in angles(44) {
            let a = a + (j % 2) as f32 * pitch * 0.5;
            let foot = j as f32 * 1.5;
            let point = |x: f32, y: f32| {
                let t = (foot + y) * radius / 59.;
                radial(a + x * pitch / 3_f32.sqrt()) * (59.5 * t.cos()) + up(11. + 59. * t.sin())
            };
            let corner = |k: usize, scale: f32| {
                let angle = k as f32 * TAU / 6.;
                point(angle.sin() * scale, angle.cos() * scale)
            };
            let center = point(0., 0.);
            let tint = if (i + j) % 3 == 0 {
                Paint(Finish::Canopy, 0xffcf84)
            } else {
                Paint(Finish::Canopy, 0xffdd9b)
            };
            for k in 0..6 {
                let (a, b) = (corner(k, 0.969), corner(k + 1, 0.969));
                m.quad([center, a, b, center], tint);
                m.quad(
                    [a, corner(k, 1.001), corner(k + 1, 1.001), b],
                    Paint(Finish::Canopy, 0xd49b57),
                );
            }
        }
    }
    m
}
