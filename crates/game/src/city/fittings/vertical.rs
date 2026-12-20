//! The lower socket stays visible in a cutaway. Its continuation belongs to
//! the same destructible cell and disappears with the upper storey.
use super::*;
use crate::view::Storey;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Span {
    Stair,
    Fluted,
    Steel,
    Brace,
}

pub(super) struct Spans {
    pub(super) foot: Handle<Mesh>,
    pub(super) landing: Handle<Mesh>,
    extensions: BTreeMap<(Storey, Span), Handle<Mesh>>,
}

impl Spans {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        let mut extensions = BTreeMap::new();
        for storey in Storey::ALL {
            for span in [Span::Stair, Span::Fluted, Span::Steel, Span::Brace] {
                extensions.insert((storey, span), meshes.add(extension(storey, span)));
            }
        }
        let mut foot = Batch::enamel();
        foot.disk(Vec3::ZERO, 0.498, 0.168, NAVY);
        foot.disk(up(0.168), 0.48, 0.032, BRASS);
        for i in 0..4 {
            tread(&mut foot, i, 0.1);
        }
        // A half landing leaves the outer turn open beside the balustrade.
        let mut landing = Batch::enamel();
        landing.block(
            Vec3::new(0., 0.06, -0.19),
            Vec3::new(1., 0.21, 0.62),
            0.,
            NAVY,
        );
        landing.block(
            Vec3::new(0., 0.18, -0.19),
            Vec3::new(1., 0.04, 0.62),
            0.,
            STONE,
        );
        landing.block(
            Vec3::new(0., -0.069, -0.35),
            Vec3::new(0.69, 0.048, 0.122),
            0.,
            NAVY,
        );
        landing.block(
            Vec3::new(0., -0.1, -0.35),
            Vec3::new(0.57, 0.018, 0.09),
            0.,
            LIGHT,
        );
        landing.ring(up(0.14), 0.46, 0.07, 0.06, BRASS);
        for s in [-1., 1.] {
            landing.block(
                Vec3::new(s * 0.454, 0.107, 0.29),
                Vec3::new(0.092, 0.187, 0.42),
                0.,
                BRASS,
            );
        }
        Self {
            foot: meshes.add(foot.mesh()),
            landing: meshes.add(landing.mesh()),
            extensions,
        }
    }
    pub(super) fn get(&self, storey: Storey, span: Span) -> Mesh3d {
        Mesh3d(self.extensions[&(storey, span)].clone())
    }
}

// Sixteen treads per turn. Keep the rise near one tenth of a tile
// instead of scaling a short flight until it resembles a ladder.
fn tread(m: &mut Batch, i: usize, h: f32) {
    let angle = i as f32 * Storey::TREAD_ANGLE;
    let p = radial(angle);
    let y = 0.2 + (i + 1) as f32 * h;
    m.block(
        p * 0.275 + up(y - 0.033),
        Vec3::new(0.15, 0.066, 0.383),
        angle,
        if i.is_multiple_of(4) { BRASS } else { STONE },
    );
    m.block(
        p * 0.424 + up(y - 0.058),
        Vec3::new(0.185, 0.105, 0.079),
        angle,
        NAVY,
    );
    let post = p * 0.448 + up(y);
    if i.is_multiple_of(2) {
        m.disk(post, 0.016, 0.316, COPPER);
    }
    m.beam(
        post + up(0.316),
        radial(angle + Storey::TREAD_ANGLE) * 0.448 + up(y + 0.316 + h),
        0.029,
        BRASS,
    );
}

fn extension(storey: Storey, span: Span) -> Mesh {
    let mut m = Batch::enamel();
    let top = storey.rise() - 0.045;
    match span {
        Span::Stair => {
            let n = storey.steps();
            let h = storey.rise() / n as f32;
            m.disk(up(0.2), 0.087, storey.rise() - 0.21, NAVY);
            for i in 4..n {
                tread(&mut m, i, h);
            }
        }
        Span::Brace => {
            // A narrow post and two knees along the outside of the rail.
            // They fit between the existing shoe plate and the beam above.
            let p = Vec3::Z * 0.455;
            let cap = top - 0.064;
            m.beam(p + up(0.2), p + up(cap), 0.084, NAVY);
            for h in [0.46, cap - 0.38] {
                m.block(p + up(h), Vec3::new(0.13, 0.065, 0.089), 0., BRASS);
            }
            for s in [-1., 1.] {
                m.beam(
                    p + up(cap - 0.36),
                    p + Vec3::X * s * 0.41 + up(cap - 0.026),
                    0.057,
                    NAVY,
                );
            }
        }
        Span::Fluted => {
            m.drum(up(1.39), 0.283, 0.24, top - 1.51, 16, STONE);
            for i in 0..12 {
                let p = radial(i as f32 * TAU / 12.);
                m.beam(
                    p * 0.282 + up(1.39),
                    p * 0.24 + up(top - 0.12),
                    0.036,
                    IVORY,
                );
            }
            m.disk(up(top - 0.12), 0.314, 0.052, BRASS);
            m.disk(up(top - 0.068), 0.444, 0.068, IVORY);
        }
        Span::Steel => {
            let h = top - 1.3;
            m.block(up(1.3 + h * 0.5), Vec3::new(0.44, h, 0.44), 0., NAVY);
            for i in 0..4 {
                let p = radial(i as f32 * TAU / 4.);
                m.beam(p * 0.22 + up(1.31), p * 0.42 + up(top - 0.05), 0.077, BRASS);
            }
            m.block(up(top - 0.04), Vec3::new(0.96, 0.08, 0.96), 0., SHADE);
        }
    }
    m.mesh()
}

// A shared open side is a railing on both decks. Never put a post across a
// route, on a stair or between a landing and the adjoining walkway.
pub(super) fn brace_yaw(grid: &TileGrid, pos: GridPos) -> Option<f32> {
    use sim::grid::PartKind;
    let above = GridPos {
        z: pos.z + 1,
        ..pos
    };
    if pos.z == 0 || grid.get(above)?.kind != PartKind::Floor {
        return None;
    }
    let open = |p| tiles::edges(p, |q| grid.get(q).is_some());
    let sides = open(pos) & open(above);
    (sides != 0).then(|| sides.trailing_zeros() as f32 * std::f32::consts::FRAC_PI_2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn braces_fit_the_edge_and_leave_the_walk_clear_at_every_rise() {
        for storey in Storey::ALL {
            let mesh = extension(storey, Span::Brace);
            for &[x, y, z] in mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
            {
                assert!(x.abs() < 0.5 && (0.41..=0.5).contains(&z));
                assert!(y >= 0.2 && y < storey.rise());
            }
        }
    }
}
