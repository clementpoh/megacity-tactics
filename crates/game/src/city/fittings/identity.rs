//! Fired enamel in the floor and on the lift apron. A quiet silhouette as well
//! as a colour identifies the proprietor, even from the overhead camera.
use super::*;
use sim::{
    grid::FactionId,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    sites::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Finish {
    Inlaid,
    Plain,
    Patched,
}

pub(super) fn finish(site: Location) -> Finish {
    use Finish::*;
    match site.building() {
        Building::Street(l) if l.outer() || (l.plot() + l.ring()).is_multiple_of(5) => Patched,
        Building::Street(l) if l.ring() < 4 && site.wing() == Wing::Front => Inlaid,
        Building::Reserve | Building::Pax => Inlaid,
        Building::Senate | Building::Caisson | Building::Skyward => Patched,
        _ => Plain,
    }
}

pub(super) fn plaque(m: &mut Batch, p: Vec3, id: FactionId) {
    let v = Vec3::new;
    let field = livery(id);
    let ink = match id {
        BIOTECH_HOUSE | PAX | RESERVE => IVORY,
        _ => NAVY,
    };
    m.disk(p, 0.41, 0.014, field);
    m.ring(p + up(0.014), 0.396, 0.031, 0.009, BRASS);
    let c = p + up(0.022);
    match id {
        SENATE => {
            m.drum(c, 0.15, 0.079, 0.021, 12, ink);
            for s in [-1., 1.] {
                for i in 0..4 {
                    let a = s * (0.56 + i as f32 * 0.58);
                    m.block(
                        c + radial(a) * 0.248,
                        v(0.068, 0.018, 0.105),
                        a + s * 0.76,
                        ink,
                    );
                }
            }
        }
        BIOTECH_HOUSE => {
            for i in 0..6 {
                m.disk(c + radial(i as f32 * 1.047) * 0.185, 0.086, 0.01, ink);
            }
            m.disk(c, 0.061, 0.013, BRASS);
        }
        WATER_MONOPOLY => {
            m.disk(c + v(0., 0., 0.056), 0.139, 0.011, ink);
            m.block(
                c + v(0., 0., -0.051),
                v(0.186, 0.02, 0.186),
                std::f32::consts::FRAC_PI_4,
                ink,
            );
            for s in [-1., 1.] {
                m.block(c + v(s * 0.224, 0., 0.), v(0.035, 0.019, 0.39), 0., ink);
            }
        }
        POWER_UTILITY => {
            m.ring(c, 0.239, 0.046, 0.012, ink);
            for i in -1..=1 {
                m.block(
                    c + v(i as f32 * 0.089, 0., 0.),
                    v(0.039, 0.021, 0.23),
                    -0.37,
                    ink,
                );
            }
        }
        RESERVE => {
            for i in 0..4 {
                m.block(
                    c + v(0., 0., i as f32 * 0.095 - 0.141),
                    v(0.4 - i as f32 * 0.063, 0.018, 0.096),
                    0.,
                    BRASS,
                );
            }
        }
        PAX => {
            m.block(c, v(0.31, 0.018, 0.31), std::f32::consts::FRAC_PI_4, ink);
            m.block(c + v(0., 0.005, -0.108), v(0.42, 0.016, 0.151), 0., ink);
            m.block(c + up(0.015), v(0.38, 0.013, 0.066), 0., BRASS);
        }
        PANORAMA | SKYWARD => {
            m.ring(c, 0.16, 0.045, 0.014, ink);
            m.disk(c, 0.063, 0.016, ink);
            if id == PANORAMA {
                for s in [-1., 1.] {
                    m.block(c + v(0., 0., s * 0.201), v(0.45, 0.019, 0.04), 0., ink);
                    m.block(c + v(s * 0.226, 0., 0.), v(0.04, 0.019, 0.44), 0., ink);
                }
            }
        }
        CAISSON => {
            for s in [-1., 1.] {
                m.block(c + v(s * 0.15, 0., 0.), v(0.076, 0.018, 0.46), 0., ink);
            }
            m.block(c, v(0.56, 0.02, 0.063), 0., ink);
        }
        _ => m.ring(c, 0.21, 0.042, 0.014, ink),
    }
}
