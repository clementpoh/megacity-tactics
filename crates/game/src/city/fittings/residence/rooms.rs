//! Domestic furniture on the same sockets as the generated room kits.
use super::*;
const MOSS: Paint = JADE.tint(0x68824d);
const SAGE: Paint = JADE.tint(0x96a673);

pub(super) struct Rooms {
    walls: [Handle<Mesh>; 3],
    couch: Handle<Mesh>,
    bed: Handle<Mesh>,
    stove: Handle<Mesh>,
    table: Handle<Mesh>,
}
impl Rooms {
    pub(super) fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            walls: [0, 1, 2].map(|i| meshes.add(wall(i))),
            couch: meshes.add(sofa()),
            bed: meshes.add(bed()),
            stove: meshes.add(kitchen()),
            table: meshes.add(table()),
        }
    }

    pub(super) fn get(&self, piece: Piece, p: GridPos) -> Option<Handle<Mesh>> {
        let model = match piece {
            Partition => &self.walls[usize::from((p.x + 3 * p.y) % 5).min(2)],
            Sofa => &self.couch,
            Cot => &self.bed,
            Kitchen => &self.stove,
            Tea => &self.table,
            _ => return None,
        };
        Some(model.clone())
    }
}

fn base() -> Batch {
    let mut m = Batch::enamel();
    m.block(up(0.075), v(1., 0.15, 1.), 0., HONEY);
    m
}
fn wall(style: usize) -> Mesh {
    let mut m = base();
    m.block(up(0.72), v(0.924, 1.12, 0.924), 0., CREAM);
    for (y, h, w, c) in [
        (0.19, 0.115, 0.996, OAK),
        (0.415, 0.342, 0.956, HONEY),
        (0.602, 0.042, 0.99, OAK),
        (1.152, 0.057, 0.956, TILE),
        (1.282, 0.085, 0.996, BRONZE),
        (1.319, 0.04, 0.922, HONEY),
    ] {
        m.block(up(y), v(w, h, w), 0., c);
    }
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2;
        let pos = |x, y, z| tangent(a) * x + radial(a) * z + up(y);
        for x in [-0.36, -0.12, 0.12, 0.36] {
            m.block(
                pos(x, 0.409, 0.481),
                v(0.204, 0.26, 0.012),
                a,
                OAK.tint(0xb98052),
            );
        }
        m.block(pos(0.434, 1.152, 0.477), v(0.027, 0.058, 0.013), a, CREAM);
        if style == 2 {
            continue;
        }
        // Framed views of the gardens and the evening tram line.
        for (z, w, h, c) in [
            (0.465, 0.466, 0.321, OAK),
            (0.475, 0.422, 0.28, GLAZE),
            (
                0.481,
                0.37,
                0.236,
                if style == 0 {
                    GLASS.tint(0x76b5b4)
                } else {
                    BLUE
                },
            ),
        ] {
            m.block(pos(0., 0.887, z), v(w, h, 0.012), a, c);
        }
        for j in -3_i32..=3 {
            let h = 0.028 + 0.018 * (j * j % 5) as f32;
            m.block(
                pos(j as f32 * 0.051, 0.77 + h * 0.5, 0.489),
                v(0.053, h, 0.005),
                a,
                if style == 0 { MOSS } else { TILE },
            );
        }
        m.block(pos(0.102, 0.94, 0.489), v(0.056, 0.056, 0.006), a, GOLD);
    }
    m.mesh()
}
const GLAZE: Paint = IVORY.tint(0xfff9e1);

fn sofa() -> Mesh {
    let mut m = base();
    m.block(up(0.284), v(0.93, 0.23, 0.693), 0., OAK);
    m.block(up(0.388), v(0.964, 0.154, 0.752), 0., MOSS);
    for s in [-1., 1.] {
        m.block(v(0.437 * s, 0.532, 0.), v(0.103, 0.206, 0.74), 0., MOSS);
        m.block(v(0.437 * s, 0.642, 0.), v(0.108, 0.042, 0.718), 0., SAGE);
        m.block(
            v(0.193 * s, 0.509, -0.079),
            v(0.378, 0.122, 0.582),
            0.,
            SAGE,
        );
        m.block(v(0.205 * s, 0.629, 0.296), v(0.403, 0.359, 0.192), 0., MOSS);
        m.block(v(0.205 * s, 0.774, 0.296), v(0.405, 0.014, 0.197), 0., SAGE);
        for x in [-0.091, 0.091] {
            m.block(
                v(0.205 * s + x, 0.696, 0.196),
                v(0.021, 0.021, 0.016),
                0.,
                TEAL,
            );
        }
    }
    m.block(v(-0.246, 0.683, 0.096), v(0.218, 0.233, 0.124), 0.23, TILE);
    for j in -2..=2 {
        let x = 0.173 + j as f32 * 0.056;
        let c = if j % 2 == 0 { CREAM } else { TEAL };
        m.block(v(x, 0.581, -0.138), v(0.056, 0.019, 0.5), 0., c);
        m.block(v(x, 0.477, -0.388), v(0.056, 0.226, 0.021), 0., c);
    }
    m.mesh()
}

fn bed() -> Mesh {
    let mut m = base();
    m.block(up(0.371), v(0.839, 0.39, 0.924), 0., OAK);
    m.block(v(0., 0.553, -0.456), v(0.909, 0.554, 0.063), 0., HONEY);
    m.block(up(0.611), v(0.866, 0.121, 0.906), 0., CREAM);
    for s in [-1., 1.] {
        m.block(
            v(s * 0.199, 0.716, -0.281),
            v(0.362, 0.102, 0.23),
            0.047 * s,
            IVORY,
        );
    }
    m.block(v(0., 0.68, 0.153), v(0.898, 0.074, 0.651), 0., TILE);
    for i in 0..5 {
        for j in 0..4 {
            let c = [TILE, CREAM, SAGE, CREAM][(i + 3 * j) % 4];
            let x = (i as f32 - 2.) * 0.178;
            m.block(
                v(x, 0.721, j as f32 * 0.153 - 0.067),
                v(0.172, 0.008, 0.148),
                0.,
                c,
            );
            if j == 3 {
                m.block(v(x, 0.589, 0.474), v(0.172, 0.264, 0.029), 0., c);
            }
        }
    }
    m.mesh()
}

fn kitchen() -> Mesh {
    let mut m = base();
    m.block(v(0., 0.36, -0.114), v(0.856, 0.424, 0.51), 0., OAK);
    for x in [-0.208, 0.208] {
        m.block(v(x, 0.363, 0.15), v(0.397, 0.373, 0.032), 0., HONEY);
        m.block(v(x, 0.487, 0.173), v(0.124, 0.022, 0.026), 0., GOLD);
        let stool = v(x, 0.15, 0.338);
        m.disk(stool, 0.074, 0.039, BRONZE);
        m.disk(stool, 0.032, 0.265, OAK);
        m.disk(stool + up(0.259), 0.124, 0.059, TEAL);
    }
    m.block(v(0., 0.568, -0.112), v(0.914, 0.049, 0.562), 0., CREAM);
    for i in 0..8 {
        for j in 0..2 {
            m.block(
                v(i as f32 * 0.112 - 0.392, 0.65 + j as f32 * 0.111, -0.387),
                v(0.108, 0.107, 0.047),
                0.,
                if (i + j) % 2 == 0 { TILE } else { CREAM },
            );
        }
    }
    for (x, h, c) in [
        (-0.324, 0.161, TEAL),
        (-0.161, 0.12, IVORY),
        (-0.011, 0.107, TILE),
    ] {
        m.disk(v(x, 0.593, -0.209), 0.067, h, c);
        m.disk(v(x, 0.593 + h, -0.209), 0.073, 0.019, HONEY);
    }
    m.disk(v(0.236, 0.594, -0.079), 0.162, 0.026, BRONZE);
    m.drum(v(0.236, 0.62, -0.079), 0.1, 0.129, 0.088, 16, TEAL);
    m.disk(v(0.236, 0.712, -0.079), 0.135, 0.017, IVORY);
    m.disk(v(0.236, 0.729, -0.079), 0.034, 0.031, BRONZE);
    m.mesh()
}

fn table() -> Mesh {
    let mut m = base();
    m.disk(up(0.164), 0.289, 0.072, OAK);
    m.drum(up(0.234), 0.183, 0.118, 0.296, 16, BRONZE);
    m.disk(up(0.527), 0.42, 0.0655, HONEY);
    for s in [-1., 1.] {
        let q = v(0.196 * s, 0.593, 0.081 * s);
        m.disk(q, 0.111, 0.015, CREAM);
        m.drum(q + up(0.015), 0.048, 0.074, 0.112, 16, TEAL);
        m.disk(q + up(0.127), 0.064, 0.004, OAK);
    }
    m.block(v(-0.065, 0.614, 0.182), v(0.186, 0.041, 0.21), -0.31, BLUE);
    m.block(
        v(-0.065, 0.641, 0.182),
        v(0.171, 0.017, 0.194),
        -0.31,
        CREAM,
    );
    m.mesh()
}
