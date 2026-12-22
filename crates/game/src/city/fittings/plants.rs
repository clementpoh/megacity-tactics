//! Standard potted plants. The moving foliage pivots at its planting height.
use super::*;

pub(super) const FERN_PIVOT: f32 = 0.46;
pub(super) const PLANTER_PIVOT: f32 = 0.53;

pub(super) fn fern(m: &mut Batch, moving: &mut Batch) {
    m.drum(up(0.15), 0.27, 0.41, 0.32, 10, CLAY);
    m.ring(up(0.45), 0.39, 0.053, 0.061, IVORY);
    moving.tree(up(FERN_PIVOT), 0.91, 3);
    for j in 0..8 {
        let a = j as f32 * 2.4;
        m.fronds(
            radial(a) * 0.23 + up(0.45),
            Vec2::new(0.17, 0.25 + (j % 3) as f32 * 0.063),
            6,
            if j % 2 == 0 { LIME } else { JADE },
        );
    }
}

pub(super) fn planter(m: &mut Batch, moving: &mut Batch) {
    let v = Vec3::new;
    m.block(up(0.33), v(0.89, 0.36, 0.82), 0., IVORY);
    m.block(up(0.51), v(0.94, 0.045, 0.89), 0., COPPER);
    for i in 0..6 {
        let p = radial(i as f32 * 1.047) * 0.26 + up(PLANTER_PIVOT);
        moving.fronds(
            p,
            Vec2::new(0.2, 0.21 + 0.05 * (i % 3) as f32),
            9,
            [JADE, GRASS, LIME][i % 3],
        );
    }
}
