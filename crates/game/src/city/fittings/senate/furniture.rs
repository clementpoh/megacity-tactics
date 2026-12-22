//! Desks and chairs share the existing furniture sockets and wear planes.
use super::*;

/// The lens is dark during play. Only the roll-call example lights one.
#[derive(Component)]
pub struct VotingLight;

pub(crate) struct Furniture {
    seats: [Handle<Mesh>; 3],
    ledger: [Handle<Mesh>; 2],
    ballot: Handle<Mesh>,
    button: Handle<Mesh>,
    dark: Handle<StandardMaterial>,
    pub(crate) daylight: Handle<StandardMaterial>,
}

impl Furniture {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut lens = Batch::enamel();
        lens.drum(Vec3::ZERO, 0.051, 0.051, 0.048, 16, IVORY);
        lens.drum(up(0.048), 0.051, 0.036, 0.021, 16, IVORY);
        lens.drum(up(0.069), 0.036, 0.012, 0.008, 16, IVORY);
        Self {
            seats: std::array::from_fn(|i| meshes.add(seat(i))),
            ledger: [false, true].map(|tea| meshes.add(ledger(tea))),
            ballot: meshes.add(ballot()),
            button: meshes.add(lens.mesh()),
            dark: materials.add(StandardMaterial {
                base_color: color(0x19554c),
                perceptual_roughness: 0.18,
                ..default()
            }),
            daylight: materials.add(StandardMaterial {
                unlit: true,
                ..default()
            }),
        }
    }

    pub(crate) fn install(
        &self,
        entity: &mut EntityCommands,
        fit: Fitting,
        pos: GridPos,
    ) -> Option<Handle<Mesh>> {
        let mesh = match fit {
            Fitting::Desk(_) => &self.ballot,
            Fitting::Furniture(Ledger) => {
                &self.ledger[usize::from((pos.x + pos.y).is_multiple_of(3))]
            }
            Fitting::Furniture(Seat) => {
                entity.with_child((
                    VotingLight,
                    Mesh3d(self.button.clone()),
                    MeshMaterial3d(self.dark.clone()),
                    Transform::from_xyz(0.371, 0.764, -0.221),
                ));
                &self.seats[usize::from((pos.x + 2 * pos.y) % 3)]
            }
            _ => return None,
        };
        Some(mesh.clone())
    }
}

fn seat(variant: usize) -> Mesh {
    let mut m = Batch::enamel();
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    // Front faces down the aisle toward the clerks.
    for s in [-1., 1.] {
        let x = 0.371 * s;
        m.block(v(x, 0.404, 0.02), v(0.122, 0.508, 0.61), 0., WALNUT);
        for (h, w, c) in [
            (0.21, 0.105, PANEL),
            (0.273, 0.023, GOLD),
            (0.663, 0.062, PANEL),
            (0.704, 0.02, GOLD),
        ] {
            m.block(v(x, h, 0.), v(0.163, w, 0.704), 0., c);
        }
        m.block(v(x, 0.459, -0.295), v(0.084, 0.26, 0.019), 0., PANEL);
        for h in [0.35, 0.568] {
            m.block(v(x, h, -0.31), v(0.034, 0.025, 0.018), 0., GOLD);
        }
        m.block(v(x, 0.756, 0.291), v(0.099, 0.587, 0.101), 0., WALNUT);
        m.disk(v(x, 1.052, 0.291), 0.059, 0.039, GOLD);
    }
    m.block(up(0.413), v(0.7, 0.074, 0.61), 0., PANEL);
    m.block(v(0., 0.492, -0.036), v(0.62, 0.086, 0.557), 0., VELVET);
    m.block(v(0., 0.5, -0.316), v(0.618, 0.012, 0.006), 0., WINE);
    m.block(v(0., 0.77, 0.313), v(0.7, 0.575, 0.102), 0., WALNUT);
    m.block(v(0., 0.789, 0.242), v(0.614, 0.456, 0.105), 0., WINE);
    m.block(v(0., 0.78, 0.208), v(0.56, 0.39, 0.075), 0., VELVET);
    for x in -2_i32..=2 {
        for y in 0..3 {
            let p = v(x as f32 * 0.108, 0.658 + y as f32 * 0.121, 0.168);
            m.block(p, v(0.022, 0.017, 0.013), 0., WINE);
            for side in [-1., 1.] {
                m.beam(
                    p + v(0., 0., 0.003),
                    p + v(0.05 * side, 0.056, 0.003),
                    0.004,
                    RED.tint(0x9c2840),
                );
            }
        }
    }
    for i in 0..12 {
        let arch = |j: i32| {
            let x = j as f32 / 18. - 0.333;
            v(x, 1.117 - 0.58 * x * x, 0.283)
        };
        m.beam(arch(i), arch(i + 1), 0.088, PANEL);
        m.beam(
            arch(i) - Vec3::Z * 0.047,
            arch(i + 1) - Vec3::Z * 0.047,
            0.016,
            GOLD,
        );
    }
    m.block(v(0., 1.056, 0.3), v(0.6, 0.054, 0.055), 0., WALNUT);
    m.block(v(0., 1.051, 0.234), v(0.17, 0.054, 0.018), 0., GOLD);
    for x in [-0.063, 0.063] {
        m.block(v(x, 1.051, 0.222), Vec3::splat(0.011), 0., WALNUT);
    }
    m.disk(v(0.371, 0.714, -0.221), 0.08, 0.031, WALNUT);
    m.disk(v(0.371, 0.745, -0.221), 0.067, 0.019, GOLD);
    m.block(v(0.371, 0.72, -0.064), v(0.096, 0.015, 0.1), 0., INK);
    if variant == 1 {
        coat(&mut m);
    }
    if variant == 2 {
        sheet(&mut m, v(-0.03, 0.54, -0.075), 0.19);
        m.block(v(-0.042, 0.555, -0.061), v(0.24, 0.013, 0.013), 0.71, INK);
    }
    m.mesh()
}

fn coat(m: &mut Batch) {
    // The jacket folds over the rail, leaving a loose sleeve on the left.
    for i in 0..12 {
        let x = -0.301 + i as f32 * 0.032;
        let fold = (x * 51.).cos() * 0.021;
        let c = if i % 4 < 2 { INK } else { NAVY.tint(0x274766) };
        let p = v(x, 1.167 - 0.51 * x * x, 0.207);
        let q = v(x, 0.72 + 0.44 * x, 0.126 + fold);
        m.beam(q, p, 0.037, c);
        m.beam(p, p + Vec3::Z * 0.191, 0.039, c);
        m.beam(
            p + Vec3::Z * 0.191,
            v(x, 0.41 + fold, 0.436 + fold),
            0.041,
            c,
        );
    }
    m.beam(v(-0.21, 1.121, 0.165), v(-0.33, 0.78, -0.06), 0.116, NAVY);
    let cuff = v(-0.323, 0.764, -0.307);
    m.beam(v(-0.33, 0.78, -0.06), cuff - Vec3::Z * 0.011, 0.121, NAVY);
    m.block(cuff, v(0.123, 0.128, 0.023), 0., GOLD);
    m.beam(
        v(-0.22, 1.143, 0.166),
        v(-0.092, 0.887, 0.101),
        0.044,
        PATINA,
    );
}

fn cabinet(h: f32) -> Batch {
    let mut m = Batch::enamel();
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    m.block(up((0.15 + h) / 2.), v(0.85, h - 0.15, 0.68), 0., WALNUT);
    for side in [-1., 1.] {
        for x in [-0.36, 0.36] {
            m.block(v(x, 0.396, side * 0.345), v(0.047, 0.408, 0.026), 0., PANEL);
        }
    }
    for (y, w, c) in [
        (0.203, 0.062, PANEL),
        (0.245, 0.014, GOLD),
        (h - 0.081, 0.03, GOLD),
        (h - 0.034, 0.068, PANEL),
    ] {
        m.block(up(y), v(0.968, w, 0.845), 0., c);
    }
    m.block(up(h - 0.003), v(0.9, 0.008, 0.76), 0., PATINA);
    m
}

fn sheet(m: &mut Batch, p: Vec3, a: f32) {
    m.block(p, v(0.238, 0.009, 0.29), a, IVORY);
    for i in 0..8 {
        let w = if i == 0 || i == 7 { 0.107 } else { 0.189 };
        m.block(
            p + up(0.005) + radial(a) * (i as f32 * 0.028 - 0.106) + tangent(a) * (w / 2. - 0.094),
            v(w, 0.002, 0.006),
            a,
            if i == 0 { WINE } else { INK },
        );
    }
}

fn lamp(m: &mut Batch, p: Vec3) {
    m.disk(p, 0.104, 0.021, GOLD);
    m.drum(p + up(0.021), 0.082, 0.028, 0.042, 12, WALNUT);
    m.disk(p + up(0.052), 0.019, 0.235, GOLD);
    let hood = p + v(0., 0.291, 0.048);
    for s in [-1., 1.] {
        m.beam(p + up(0.138), hood + v(0.167 * s, 0., 0.), 0.014, GOLD);
    }
    m.block(
        hood - up(0.025),
        v(0.312, 0.017, 0.142),
        0.,
        LIGHT.tint(0xffebad),
    );
    for j in 0..12 {
        let at = |i: i32, x: f32| {
            let angle = i as f32 * PI / 12.;
            hood + v(x, 0.095 * angle.sin() - 0.023, 0.09 * angle.cos())
        };
        m.quad(
            [
                at(j, -0.156),
                at(j, 0.156),
                at(j + 1, 0.156),
                at(j + 1, -0.156),
            ],
            JADE.tint(0x078155),
        );
        for x in [-0.156, 0.156] {
            let hub = hood + v(x, -0.023, 0.);
            let tip = [hub, at(j, x), at(j + 1, x), hub];
            m.quad(
                if x < 0. {
                    tip
                } else {
                    [hub, tip[2], tip[1], hub]
                },
                PATINA,
            );
            m.beam(at(j, x), at(j + 1, x), 0.012, GOLD);
        }
    }
}

fn ledger(tea: bool) -> Mesh {
    let mut m = cabinet(work::CABINET);
    let top = up(work::CABINET);
    lamp(&mut m, top + v(0.243, 0., -0.232));
    m.block(
        top + v(-0.114, 0.019, 0.089),
        v(0.548, 0.035, 0.338),
        0.,
        WINE,
    );
    for x in [-0.243, 0.013] {
        sheet(&mut m, top + v(x, 0.041, 0.089), 0.);
    }
    m.block(
        top + v(-0.127, 0.048, 0.154),
        v(0.015, 0.006, 0.268),
        0.,
        WINE,
    );
    if tea {
        let cup = top + v(0.294, 0., 0.198);
        m.disk(cup, 0.114, 0.011, IVORY);
        m.drum(cup + up(0.011), 0.054, 0.079, 0.099, 16, IVORY);
        m.disk(cup + up(0.11), 0.081, 0.005, GOLD);
        m.disk(cup + up(0.115), 0.072, 0.001, OAK);
        for i in 0..9 {
            let handle = |j: i32| {
                cup + v(
                    0.06 + 0.051 * (PI * j as f32 / 9.).sin(),
                    0.067 + 0.038 * (PI * j as f32 / 9.).cos(),
                    0.,
                )
            };
            m.beam(handle(i), handle(i + 1), 0.013, IVORY);
        }
    } else {
        m.block(
            top + v(0.244, 0.012, 0.124),
            v(0.018, 0.02, 0.28),
            0.21,
            INK,
        );
    }
    m.mesh()
}

fn ballot() -> Mesh {
    let mut m = cabinet(0.67);
    let top = up(0.67);
    lamp(&mut m, top + v(0.231, 0., -0.254));
    let box_at = top + v(-0.247, 0., -0.195);
    m.block(box_at + up(0.136), v(0.344, 0.272, 0.32), 0., WINE);
    m.block(box_at + up(0.272), v(0.361, 0.026, 0.34), 0., GOLD);
    m.block(box_at + up(0.286), v(0.24, 0.009, 0.038), 0., INK);
    for x in [-0.377, -0.117] {
        m.block(top + v(x, 0.135, -0.031), v(0.013, 0.269, 0.014), 0., GOLD);
    }
    // The same loop and broken outer ridge on both visitor passes.
    for (x, z, a) in [(-0.09, 0.177, 0.106), (0.201, 0.14, -0.148)] {
        let p = top + v(x, 0.009, z);
        let at = |dx, dz| p + tangent(a) * dx + radial(a) * dz;
        m.block(p, v(0.238, 0.014, 0.31), a, IVORY);
        m.block(at(0., -0.113) + up(0.008), v(0.239, 0.003, 0.042), a, WINE);
        m.block(at(0., 0.117) + up(0.008), v(0.159, 0.003, 0.009), a, PATINA);
        for j in 0..6 {
            let r = 0.012 + 0.011 * j as f32;
            let mark = |i: i32| {
                let t = i as f32 * TAU / 24.;
                at(r * t.cos() + 0.007 * (2. * t).sin(), r * 1.17 * t.sin()) + up(0.009)
            };
            for i in 0..if j > 3 { 19 } else { 23 } {
                m.beam(mark(i), mark(i + 1), 0.0043, INK);
            }
        }
    }
    m.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn senate_furniture_stays_inside_its_cell() {
        for mesh in [
            seat(0),
            seat(1),
            seat(2),
            ledger(true),
            ledger(false),
            ballot(),
        ] {
            for &[x, y, z] in mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
            {
                assert!(
                    x.abs() <= 0.5 && z.abs() <= 0.5 && (0.0..1.4).contains(&y),
                    "{x}, {y}, {z}"
                );
            }
        }
    }
}
