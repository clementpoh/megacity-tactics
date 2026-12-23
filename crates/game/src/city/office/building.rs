//! Cut stone, open roof timbers and the foundations of the inherited office.
use super::*;

const HALF_BAY: f32 = BAY_WIDTH * 0.5;
const FLOOR_FRONT: f32 = 1.57;
const CUT: Paint = Paint(Finish::Limestone, 0xbca98a);
const SHADOW: Paint = Paint(Finish::Concrete, 0x3d3732);
const TIMBER: Paint = Paint(Finish::Oak, 0x553b28);

pub(super) fn frame() -> Batch {
    let mut m = Batch::default();
    m.block(
        v(0., 0., -2.1),
        v(200., 120., 0.8),
        0.,
        Paint(Finish::Canvas, 0x142f3b),
    );
    roof(&mut m);
    footing(&mut m);
    for y in [-4.5, -1.5, 1.5] {
        m.block(up(y), v(HALF_WIDTH * 2., 0.22, 3.24), 0., CUT);
        m.block(v(0., y - 0.112, 1.54), v(16.8, 0.035, 0.15), 0., SHADOW);
    }
    for x in [-HALF_BAY, HALF_BAY] {
        m.block(v(x, 0.26, 0.), v(0.24, 9.58, 3.28), 0., CUT);
    }
    m
}

// Pool light in the centre, with deeper shade along the floor and side walls.
pub(super) fn recess(p: Vec3) -> f32 {
    let edge = (p.x.abs() / (HALF_BAY - 0.1)).min(1.);
    let contact = (1. - (p.y - 0.15).abs() / 0.6).max(0.);
    let back = (-p.z / 1.35).clamp(0., 1.);
    (1. - 0.73 * edge.powi(2)) * (1. - 0.59 * contact) * (1. - 0.36 * back)
}

pub(super) fn interior(i: usize) -> Batch {
    let mut m = Batch::default();
    let height = bay_height(i);
    if bay(i).x != 0. {
        let side = bay(i).x.signum();
        window(&mut m, Vec3::X * side * HALF_BAY, side, height);
    }
    // Split the wall and floor so the shaded corners interpolate across
    // the room, without seams or additional materials.
    let wall = if PLAN[i] == Space::Archive {
        SHADOW
    } else {
        PLASTER
    };
    let strip = (HALF_BAY - 0.1) / 9.;
    for j in -4..=4 {
        let x = j as f32 * strip * 2.;
        let panel = |z, y, h| {
            let a = v(x - strip, y, z);
            let b = v(x + strip, y, z);
            [a, b, b + up(h), a + up(h)]
        };
        for (z, y, h, paint) in [
            (-1.34, 1.24, height - 1.34, wall),
            (
                -1.277,
                0.15,
                1.1,
                if PLAN[i] == Space::Archive {
                    TEAL
                } else {
                    TILE
                },
            ),
        ] {
            m.quad(panel(z, y, h), paint);
        }
        let a = v(x - strip, 0.15, FLOOR_FRONT);
        let b = v(x + strip, 0.15, FLOOR_FRONT);
        m.quad(
            [a, b, b - Vec3::Z * 2.85, a - Vec3::Z * 2.85],
            Paint(Finish::Terrazzo, 0xffdbab),
        );
    }
    m.block(
        v(0., 1.24, -1.235),
        v(2. * HALF_BAY - 0.2, 0.065, 0.09),
        0.,
        TEAL,
    );
    for z in [1.25, 1.36] {
        m.block(
            v(0., 0.154, z),
            v(2. * HALF_BAY - 0.6, 0.01, 0.032),
            0.,
            BRASS,
        );
    }
    for s in [-1., 1.] {
        m.block(
            v(s * (HALF_BAY - 0.34), 0.154, 0.),
            v(0.032, 0.01, 2.48),
            0.,
            BRASS,
        );
        let pipe = v(s * (HALF_BAY - 0.28), 0.15, -1.06);
        m.disk(pipe, 0.059, height - 0.24, BRASS);
        for h in [0.14, 1.08, height - 0.52] {
            m.disk(pipe + up(h), 0.078, 0.064, IRON);
        }
    }
    if matches!(PLAN[i], Space::Dispatch | Space::Archive) {
        hall(&mut m, PLAN[i] == Space::Dispatch);
    }
    m
}

fn roof(m: &mut Batch) {
    // Expose the joists in section under the flat crown and each sloping wing.
    m.block(v(0., 5.06, 0.), v(17.5, 0.2, 3.24), 0., CUT);
    m.block(
        v(0., 5.49, -1.5),
        v(12.22, 0.68, 0.18),
        0.,
        TIMBER.tint(0x261d19),
    );
    m.block(
        v(0., 5.81, 0.),
        v(12.2, 0.13, 3.46),
        0.,
        TIMBER.tint(0x31251e),
    );
    m.block(v(0., 5.91, 0.), v(12.22, 0.075, 3.54), 0., IRON);
    for i in -6..=6 {
        let x = i as f32 * 1.01;
        m.block(v(x, 5.46, 0.), v(0.098, 0.68, 3.24), 0., TIMBER);
        m.block(v(x, 5.46, 1.635), v(0.087, 0.64, 0.04), 0., SHADE);
    }
    m.block(v(0., 5.91, 1.77), v(12.26, 0.037, 0.048), 0., SHADE);
    for s in [-1., 1.] {
        let high = v(6.07 * s, 5.88, 0.);
        let low = v(8.88 * s, 4.94, 0.);
        for z in [-1.46, -0.48, 0.5, 1.56] {
            let d = Vec3::Z * z;
            m.beam(high + d, low + d, 0.15, TIMBER);
            m.beam(
                high.lerp(low, 0.35) + d,
                v(6.32 * s, 5.13, z),
                0.096,
                TIMBER,
            );
        }
        m.beam(high + Vec3::Z * 1.81, low + Vec3::Z * 1.81, 0.049, SHADE);
        let front = Vec3::Z * 1.75;
        let mut top = [high - front, high + front, low + front, low - front];
        if s < 0. {
            top.reverse();
        }
        m.quad(top.map(|p| p + up(0.075)), IRON);
        top.reverse();
        m.quad(top, TIMBER);
        m.beam(high + front, low + front, 0.107, IRON);
        m.block(v(s * 6.07, 5.52, 1.665), v(0.15, 0.85, 0.09), 0., CUT);
        m.block(v(s * 8.56, 4.91, 0.), v(0.59, 0.2, 3.3), 0., CUT);
    }
}

fn footing(m: &mut Batch) {
    m.block(v(0., -5.06, 0.25), v(16.8, 0.91, 1.4), 0., SHADOW);
    m.block(v(0., -4.69, 0.), v(16.94, 0.18, 3.21), 0., IRON);
    for x in [-HALF_WIDTH, -HALF_BAY, HALF_BAY, HALF_WIDTH] {
        m.block(v(x, -4.86, 0.), v(0.49, 0.73, 3.35), 0., CUT);
        m.block(v(x, -5.2, 0.), v(0.81, 0.29, 3.47), 0., CUT);
    }
    // Only the head of the barred lift below Containment is exposed.
    let head = v(BAY_WIDTH, -4.77, 1.126);
    m.block(head - up(0.34), v(2.28, 0.72, 0.14), 0., IRON);
    for j in -5..=5 {
        let post = head + v(j as f32 * 0.2, -0.35, 0.09);
        m.block(post, v(0.056, 0.68, 0.06), 0., SHADE);
    }
    for s in [-1., 1.] {
        m.beam(
            head + v(s * 1.07, -0.09, 0.14),
            head + v(0., -0.51, 0.14),
            0.076,
            BRASS,
        );
        for x in [1.53, 1.72] {
            m.disk(head + v(s * x, -0.71, -0.06), 0.065, 0.78, BRASS);
        }
    }
    round(m, head + v(0., -0.41, 0.21), 0.173, BRASS);
    round(m, head + v(0., -0.41, 0.23), 0.133, RED);
    m.block(
        v(0., -35.34, 0.389),
        v(200., 60., 2.5),
        0.,
        Paint(Finish::Canvas, 0x362b24),
    );
}

fn window(m: &mut Batch, edge: Vec3, side: f32, h: f32) {
    m.block(edge + up(h / 2.), v(0.36, h, FLOOR_FRONT * 2.), 0., CUT);
    let centre = edge + v(side * 0.04, 1.55, 1.6);
    m.block(centre, v(0.39, 1.53, 0.11), 0., IRON);
    for j in [-1., 0., 1.] {
        m.block(
            centre + v(0., 0.47 * j, 0.065),
            v(0.294, 0.411, 0.035),
            0.,
            GLASS,
        );
    }
    for y in [0.16, 0.76, 2.34, h - 0.15] {
        m.block(edge + v(0., y, 1.48), v(0.475, 0.15, 0.41), 0., CUT);
    }
    for (y, height) in [(0.36, 0.73), ((h + 2.34) / 2., h - 2.34)] {
        m.block(edge + v(0., y, 1.52), v(0.396, height, 0.25), 0., CUT);
    }
}

// Broad curved haunches spring from fluted stone piers. The deep underside
// casts a dark line behind the lighter lip at the cut.
fn arch(m: &mut Batch, foot: Vec3, side: f32) {
    let corner = foot + v(0., 3.43, 0.);
    let bend = |i: usize| {
        let a = FRAC_PI_2 * i as f32 / 12.;
        corner + v(side * 0.84 * (1. - a.cos()), 0.78 * (a.sin() - 1.), 0.)
    };
    for i in 0..12 {
        let a = bend(i);
        let b = bend(i + 1);
        let depth = Vec3::Z * 1.44;
        let mut face = [corner, a, b, corner];
        let mut soffit = [a, a - depth, b - depth, b];
        if side < 0. {
            face.swap(1, 2);
            soffit.reverse();
        }
        m.quad(face, CUT);
        m.quad(soffit, SHADE);
        m.beam(a, b, 0.07, STONE);
    }
}

fn hall(m: &mut Batch, dispatch: bool) {
    // Three ceiling bays. The archive's hanging lantern picks out just the door.
    for s in [-1., 1.] {
        let x = if dispatch { 1.12 } else { 1.26 };
        let base = v(x * s, 0., -0.17);
        m.block(base + up(1.8), v(0.259, 3.37, 0.48), 0., CUT);
        for i in -1..=1 {
            m.block(
                base + v(0.075 * i as f32, 1.39, 0.253),
                v(0.044, 2.45, 0.048),
                0.,
                STONE,
            );
        }
        m.block(base + up(2.59), v(0.31, 0.12, 0.59), 0., STONE);
        for d in [-1., 1.] {
            arch(m, base + v(0.128 * d, 0., 0.29), d);
        }
        arch(m, v(2.62 * s, 0., 1.59), -s);
        m.block(v(x * s, 3.39, 0.), v(0.3, 0.19, 3.2), 0., CUT);
    }
    if dispatch {
        for z in [-0.98, -0.27, 0.44, 1.15] {
            m.block(v(0., 3.39, z), v(5.2, 0.11, 0.108), 0., CUT);
        }
        for x in [-1.76, 0., 1.76] {
            let row = v(x, 2.82, -1.247);
            m.block(row, v(1.57, 0.51, 0.13), 0., TIMBER);
            for j in -4..=4 {
                m.block(
                    row + v(j as f32 * 0.165, 0., 0.088),
                    v(0.14, 0.35, 0.06),
                    0.,
                    LIGHT,
                );
            }
        }
    } else {
        m.block(v(0., 1.77, -1.184), v(2.44, 3.34, 0.09), 0., PLASTER);
    }
}

pub(super) fn packed(i: usize) -> Batch {
    let mut m = Batch::default();
    let sign = bay(i).x.signum();
    let crates = (i / 3) * 2 + usize::from(sign > 0.);
    // Slatted shutters with the contents still visible behind the temporary barrier.
    for j in -6..=6 {
        m.block(
            v(0.378 * j as f32, 1.48, -1.14),
            v(0.361, 2.64, 0.14),
            0.,
            IRON,
        );
    }
    for y in [0.38, 2.61] {
        m.block(v(0., y, -1.), v(5.04, 0.064, 0.09), 0., BRASS);
    }
    for j in 0..crates {
        crate_box(
            &mut m,
            v(
                sign * (2.04 - (j % 3) as f32 * 0.87),
                0.15 + 0.64 * (j / 3) as f32,
                -0.34,
            ),
            0.8,
        );
    }
    // Loose dust sheet over an instrument. A scalloped hem hangs clear of the floor.
    let foot = v(-sign * 1.48, 0.15, 0.);
    let height = 1.1 + 0.19 * (crates - 2) as f32;
    let vertex = |k: usize, row: usize| {
        let a = TAU * k as f32 / 32.;
        let fold = 0.065 * (a * 7.).cos();
        let (r, y) = match row {
            0 => (0.81 + fold, 0.05 + fold),
            1 => (0.65 + fold, height - 0.25),
            2 => (0.49, height),
            _ => (0., height + 0.06),
        };
        foot + radial(a) * r + up(y)
    };
    for k in 0..32 {
        for h in 0..3 {
            m.quad(
                [
                    vertex(k, h),
                    vertex(k + 1, h),
                    vertex(k + 1, h + 1),
                    vertex(k, h + 1),
                ],
                LINEN.tint(0xab9f89),
            );
        }
    }
    for s in [-1., 1.] {
        m.block(v(s * 2.19, 0.5, 1.16), v(0.086, 0.7, 0.09), 0., BRASS);
        m.block(v(s * 2.19, 0.18, 1.16), v(0.48, 0.07, 0.32), 0., IRON);
    }
    let width = 4.68;
    m.block(v(0., 0.75, 1.17), v(width, 0.185, 0.077), 0., DARK);
    for k in -9..=9 {
        let p = v(k as f32 * width / 19., 0.75, 1.216);
        m.beam(p - v(0.067, 0.063, 0.), p + v(0.067, 0.063, 0.), 0.09, SUN);
    }
    m
}

pub(super) fn repairs() -> Batch {
    let mut m = Batch::default();
    for side in [-1., 1.] {
        m.beam(
            v(side * 0.38, 0.15, 1.39),
            v(side * 0.38, 2.56, 0.76),
            0.084,
            OAK,
        );
    }
    for i in 1..9 {
        let p = v(0., 0.15 + i as f32 * 0.27, 1.39 - i as f32 * 0.07);
        m.block(p, v(0.76, 0.061, 0.1), 0., STONE);
    }
    pendant(&mut m, -1., 2., SUN);
    m
}
