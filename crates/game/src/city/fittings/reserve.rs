//! Founders’ Reserve. Three traces of a transaction, each on a single prop.
use super::*;
use std::f32::consts::{FRAC_PI_4, PI, TAU};
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

mod galleries;
pub(super) use galleries::bay;

const BLACK: Paint = NAVY.tint(0x20212c);
const WALNUT: Paint = OAK.tint(0x673524);
const FELT: Paint = JADE.tint(0x08644f);
const GREEN: Paint = COPPER.tint(0x16b78a);
const STEEL: Paint = NAVY.tint(0x52687b);
const WINE: Paint = RED.tint(0x862237);
const WAX: Paint = RED.tint(0xe4422c);
pub(super) const TOP: f32 = 0.535;

fn desk(m: &mut Batch, body: Paint, top: Paint) {
    m.block(up(0.31), v(0.868, 0.32, 0.7), 0., body);
    m.block(up(0.188), v(0.902, 0.07, 0.73), 0., BLACK);
    for s in [-1., 1.] {
        for x in [-0.379, 0.379] {
            m.block(v(x, 0.343, s * 0.354), v(0.029, 0.24, 0.019), 0., BRASS);
        }
        m.block(v(0., 0.349, s * 0.355), v(0.641, 0.155, 0.026), 0., top);
        m.block(v(0., 0.368, s * 0.385), v(0.178, 0.031, 0.049), 0., BRASS);
    }
    m.block(up(0.462), v(0.924, 0.022, 0.745), 0., BRASS);
    m.block(up(0.504), v(0.96, 0.062, 0.802), 0., top);
}

// The seal touches the bond once per stroke. The knob slides in the brass guide.
pub(super) fn stamp(t: f32) -> Transform {
    Transform::from_xyz(0., -0.084 * (0.5 + 0.5 * (t * 3.5).cos()).powi(5), 0.)
}

pub(super) fn bonds(m: &mut Batch, moving: &mut Batch) {
    desk(m, BLACK, NAVY.tint(0x373643));
    let p = v(-0.19, TOP, 0.04);
    m.block(p + up(0.018), v(0.413, 0.036, 0.416), 0., BRASS);
    m.block(p + v(0., 0.04, 0.083), v(0.308, 0.008, 0.39), 0., IVORY);
    // The ruled certificate sits beneath the die even at full travel.
    for side in [-1., 1.] {
        m.block(
            p + v(0.136 * side, 0.045, 0.083),
            v(0.009, 0.002, 0.356),
            0.,
            OAK,
        );
    }
    for z in [0.152, 0.171, 0.19] {
        m.block(p + v(0., 0.045, z), v(0.171, 0.002, 0.007), 0., STEEL);
    }
    m.disk(p + v(0., 0.044, 0.234), 0.026, 0.003, WAX);
    for side in [-1., 1.] {
        m.block(
            p + v(side * 0.174, 0.131, -0.092),
            v(0.041, 0.203, 0.061),
            0.,
            BRASS,
        );
        m.beam(
            p + v(side * 0.174, 0.211, -0.092),
            p + up(0.228),
            0.047,
            BRASS,
        );
    }
    m.disk(p + up(0.193), 0.071, 0.066, BRASS);
    moving.disk(p + up(0.128), 0.105, 0.017, WAX);
    moving.drum(p + up(0.145), 0.108, 0.041, 0.043, 16, BLACK);
    moving.disk(p + up(0.182), 0.026, 0.175, BRASS);
    moving.drum(p + up(0.357), 0.045, 0.092, 0.044, 16, WINE);
    moving.disk(p + up(0.401), 0.092, 0.029, WAX);
    for i in 0..4 {
        let q = v(
            0.223,
            TOP + 0.006 + i as f32 * 0.014,
            0.199 - i as f32 * 0.056,
        );
        m.block(q, v(0.337, 0.013, 0.18), 0.08 * i as f32, IVORY);
        m.disk(q + v(0.093, 0.007, 0.037), 0.031, 0.005, WAX);
        m.block(
            q + v(-0.045, 0.008, 0.047),
            v(0.134, 0.003, 0.012),
            0.,
            STEEL,
        );
    }
    let bell = v(0.247, TOP, -0.205);
    m.disk(bell, 0.14, 0.044, BLACK);
    m.drum(bell + up(0.044), 0.127, 0.104, 0.065, 20, BRASS);
    m.drum(bell + up(0.109), 0.104, 0.051, 0.036, 20, SUN);
    m.disk(bell + up(0.145), 0.016, 0.041, BLACK);
    m.disk(bell + up(0.186), 0.042, 0.016, BRASS);
}

pub(super) fn carriage(t: f32) -> Transform {
    let beat = (t * 5.).rem_euclid(10.);
    let step = if beat < 9. {
        beat.floor() + ((beat.fract() - 0.8) * 5.).max(0.)
    } else {
        9. * (10. - beat)
    };
    Transform::from_xyz(0.054 - step * 0.012, 0., 0.)
}

pub(super) fn letters(m: &mut Batch, moving: &mut Batch) {
    desk(m, WALNUT, OAK);
    let p = v(-0.164, TOP, 0.018);
    m.block(p + up(0.048), v(0.543, 0.096, 0.506), 0., FELT);
    m.block(p + v(0., 0.142, -0.093), v(0.528, 0.134, 0.231), 0., GREEN);
    m.block(p + v(0., 0.095, 0.125), v(0.465, 0.02, 0.233), 0., BLACK);
    for row in 0..3 {
        for col in 0..8 {
            let q = p + v(
                col as f32 * 0.054 - 0.189,
                0.105,
                0.057 + row as f32 * 0.055,
            );
            m.drum(q, 0.018, 0.021, 0.021, 8, IVORY);
        }
    }
    m.block(p + v(0., 0.118, 0.224), v(0.253, 0.026, 0.031), 0., IVORY);
    let roller = p + v(0., 0.247, -0.135);
    moving.beam(
        roller - Vec3::X * 0.231,
        roller + Vec3::X * 0.231,
        0.082,
        BLACK,
    );
    for s in [-1., 1.] {
        moving.block(
            roller + Vec3::X * (s * 0.245),
            v(0.03, 0.093, 0.093),
            0.,
            BRASS,
        );
    }
    let paper = roller + v(0., 0.113, -0.029);
    moving.block(paper, v(0.322, 0.188, 0.012), 0., IVORY);
    for i in 0..5 {
        moving.block(
            paper + v(-0.018, i as f32 * 0.022 - 0.043, 0.007),
            v(if i == 0 { 0.11 } else { 0.213 }, 0.006, 0.003),
            0.,
            STEEL,
        );
    }
    // A cup ring on the stack of outgoing letters.
    let tray = v(0.272, TOP, 0.106);
    m.block(tray + up(0.034), v(0.315, 0.068, 0.429), 0., WALNUT);
    for i in 0..5 {
        m.block(
            tray + up(0.077 + 0.018 * i as f32),
            v(0.276, 0.018, 0.377),
            0.058 * ((i % 3) as f32 - 1.),
            if i % 2 == 0 { IVORY } else { SHADE },
        );
    }
    for i in 0..3 {
        m.block(
            tray + v(0., 0.159, -0.151 + i as f32 * 0.019),
            v(0.163, 0.003, 0.006),
            0.,
            STEEL,
        );
    }
    m.ring(tray + v(-0.016, 0.158, 0.015), 0.088, 0.014, 0.003, OAK);
    lamp(m, v(0.272, TOP, -0.232), 0.42);
}

fn lamp(m: &mut Batch, p: Vec3, size: f32) {
    m.disk(p, 0.272 * size, 0.078 * size, BRASS);
    m.disk(p + up(0.07 * size), 0.048 * size, 0.7 * size, BRASS);
    let q = p + up(0.76 * size);
    m.block(q, v(0.81, 0.105, 0.4) * size, 0., IVORY);
    // The glass curls over the bulb in a half cylinder with brass end caps.
    let end = Vec3::X * 0.427 * size;
    let curve = |i: i32| {
        let angle = i as f32 * PI / 12.;
        q + v(0., 0.04 + 0.232 * angle.sin(), 0.232 * angle.cos()) * size
    };
    for i in 0..12 {
        let (a, b) = (curve(i), curve(i + 1));
        m.quad(
            [a + end, b + end, b - end, a - end],
            if i < 7 { GREEN } else { FELT },
        );
        m.quad([q + end, b + end, a + end, a + end], GREEN);
        m.quad([q - end, a - end, b - end, b - end], FELT);
    }
    for s in [-1., 1.] {
        m.block(
            q + end * s + up(size * 0.096),
            v(0.052, 0.073, 0.08) * size,
            0.,
            BRASS,
        );
    }
}

pub(super) fn rattle(t: f32) -> Transform {
    Transform::from_xyz(
        0.014 * (t * 31.).sin() * (0.5 + 0.5 * (t * 3.2).cos()).powi(4),
        0.,
        0.,
    )
}

pub(super) fn packets(m: &mut Batch, moving: &mut Batch) {
    desk(m, BLACK, STEEL);
    let p = up(TOP);
    m.block(p + up(0.073), v(0.747, 0.146, 0.526), 0., WINE);
    m.block(p + up(0.145), v(0.69, 0.018, 0.481), 0., SHADE);
    m.block(p + v(0., 0.246, -0.253), v(0.747, 0.43, 0.067), 0., WINE);
    m.block(p + v(0., 0.284, -0.218), v(0.681, 0.292, 0.022), 0., STONE);
    let lining = p + v(0., 0.284, -0.203);
    for side in [-1., 1.] {
        m.block(lining + up(side * 0.124), v(0.631, 0.009, 0.009), 0., OAK);
        m.block(
            lining + Vec3::X * (side * 0.311),
            v(0.009, 0.244, 0.009),
            0.,
            OAK,
        );
        for i in 0..3 {
            let wing = lining
                + v(
                    side * (0.154 - 0.021 * i as f32),
                    0.032 - i as f32 * 0.032,
                    0.,
                );
            m.block(wing, v(0.17 - i as f32 * 0.043, 0.018, 0.01), 0., WINE);
        }
        let tip = lining + Vec3::X * (side * 0.085);
        for end in [-1., 1.] {
            m.beam(tip, lining + up(0.085 * end), 0.016, WINE);
        }
    }
    for x in [-0.333, 0.333] {
        m.block(p + v(x, 0.078, 0.257), v(0.041, 0.146, 0.022), 0., BRASS);
        m.block(p + v(x, 0.427, -0.251), v(0.081, 0.069, 0.073), 0., BRASS);
    }
    m.block(p + v(0., 0.11, 0.272), v(0.139, 0.1, 0.031), 0., BRASS);
    for i in -1..=1 {
        let q = p + v(i as f32 * 0.218, 0.154, 0.026);
        let packet = if i == 0 { &mut *moving } else { &mut *m };
        packet.block(q + up(0.036), v(0.179, 0.072, 0.298), 0., IVORY);
        packet.block(q + up(0.073), v(0.023, 0.004, 0.298), 0., WALNUT);
        packet.block(q + up(0.073), v(0.179, 0.005, 0.022), 0., WALNUT);
        packet.disk(q + up(0.075), 0.057, 0.017, WAX);
        packet.ring(q + up(0.092), 0.037, 0.007, 0.004, WINE);
    }
}

pub(super) fn paving(m: &mut Batch, area: Area, variant: u8) {
    let lane = variant == 2;
    let base = match area {
        Area::Banking => {
            if lane {
                BLACK
            } else if variant == 0 {
                IVORY
            } else {
                STONE.tint(0xeee1c9)
            }
        }
        Area::Offices => {
            if lane {
                FELT
            } else {
                WALNUT
            }
        }
        Area::Vault => {
            if lane {
                STEEL
            } else if variant == 0 {
                NAVY.tint(0x303848)
            } else {
                NAVY.tint(0x384250)
            }
        }
        _ => unreachable!(),
    };
    m.block(up(0.066), v(1., 0.188, 1.), 0., base);
    if !lane {
        if area == Area::Offices {
            for i in 0..5 {
                let c = OAK.tint([0xc58d62, 0xbd8056, 0xd19364, 0xb5794d, 0xd09a6b][i]);
                let (x, z, yaw) = if variant == 0 {
                    (0., i as f32 * 0.2 - 0.4, 0.)
                } else {
                    (i as f32 * 0.2 - 0.4, 0., PI / 2.)
                };
                m.block(v(x, 0.163, z), v(0.991, 0.008, 0.193), yaw, c);
            }
        }
        return;
    }
    for side in [-1., 1.] {
        m.block(v(side * 0.436, 0.162, 0.), v(0.032, 0.007, 1.), 0., BRASS);
        match area {
            Area::Banking => {
                for i in 0..3 {
                    m.block(
                        v(
                            side * (0.233 - i as f32 * 0.023),
                            0.165,
                            0.068 - i as f32 * 0.068,
                        ),
                        v(0.282 - i as f32 * 0.048, 0.009, 0.04),
                        0.,
                        BRASS,
                    );
                }
            }
            Area::Offices => m.block(v(side * 0.352, 0.163, 0.), v(0.015, 0.008, 1.), 0., STONE),
            _ => {
                for i in -1..=1 {
                    let q = v(side * 0.304, 0.16, i as f32 * 0.331);
                    m.disk(q, 0.093, 0.006, BLACK);
                    m.disk(q + up(0.006), 0.061, 0.007, BRASS);
                }
            }
        }
    }
    if area == Area::Banking {
        m.block(up(0.171), v(0.31, 0.009, 0.31), FRAC_PI_4, BRASS);
        m.block(up(0.178), v(0.221, 0.006, 0.221), FRAC_PI_4, BLACK);
        m.block(up(0.182), v(0.123, 0.005, 0.123), FRAC_PI_4, IVORY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn positions(mesh: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .copied()
            .map(Vec3::from_array)
    }

    #[test]
    fn reserve_desks_stay_in_one_cell_during_each_cycle() {
        for (piece, pose) in [
            (BondPress, stamp as fn(f32) -> Transform),
            (Typewriter, carriage),
            (CustodyBox, rattle),
        ] {
            let (body, part) = mesh(piece);
            let part = part.unwrap();
            let inside = |p: Vec3| {
                p.is_finite() && p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.).contains(&p.y)
            };
            assert!(positions(&body).all(inside), "{piece:?}");
            for i in 0..=240 {
                let t = pose(i as f32 / 60.);
                assert!(
                    positions(&part).all(|p| inside(t.transform_point(p))),
                    "{piece:?}"
                );
            }
        }
        let bottom = |t| {
            positions(&mesh(BondPress).1.unwrap())
                .map(|p| stamp(t).transform_point(p).y)
                .fold(1., f32::min)
        };
        assert!((bottom(0.) - TOP - 0.044).abs() < 0.0001);
        assert!(bottom(0.9) > TOP + 0.12);
    }

    #[test]
    fn reserve_galleries_leave_the_grid_clear_and_cut_away_with_the_lights() {
        for area in [Area::Banking, Area::Offices, Area::Vault] {
            for j in [-3, -2, -1, 1, 2, 3] {
                let (mut low, mut high, mut lit) =
                    (Batch::enamel(), Batch::enamel(), Batch::enamel());
                bay(&mut low, &mut high, &mut lit, Vec3::NEG_Z * 12., area, j, 2);
                let safe =
                    |p: Vec3| p.is_finite() && p.x.abs() <= 1.7251 && p.z < -12. && p.z > -16.;
                assert!(positions(&low.mesh()).all(|p| safe(p) && p.y < 0.6));
                assert!(positions(&high.mesh()).all(safe));
                if area != Area::Offices {
                    assert!(positions(&lit.mesh()).all(safe));
                }
            }
        }
    }
    #[test]
    fn reserve_desk_motion_leaves_with_the_counter_in_all_six_sections() {
        use crate::{CellPos, MapGrid, MapViewPlugin, battle_view::BattleSim, playtest};
        use sim::sites::Building;
        let mut count = 0;
        for site in Building::Reserve.locations() {
            let mut plan = playtest::areas()
                .find(|p| p.location.area() == site.area())
                .unwrap();
            plan.location = site;
            let mut sim = BattleSim::new(plan.start());
            sim.launch(plan);
            let grid = sim.start().grid().clone();
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_plugins(bevy::asset::AssetPlugin::default())
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .init_resource::<ButtonInput<KeyCode>>()
                .add_plugins(MapViewPlugin {
                    grid: grid.clone(),
                    focus: (13., 13.),
                })
                .insert_resource(sim);
            let desk = site.reception();
            let expected = traces::desk_model(site).unwrap();
            let parts = |app: &mut App| {
                app.update();
                let world = app.world_mut();
                world
                    .query::<(&ChildOf, &motion::Moving)>()
                    .iter(world)
                    .filter(|(parent, part)| {
                        matches!(part, motion::Moving::Fitting(piece) if *piece == expected)
                            && world
                                .get::<CellPos>(parent.parent())
                                .is_some_and(|p| p.0 == desk)
                    })
                    .count()
            };
            assert_eq!(parts(&mut app), 1, "{site:?}");
            app.world_mut()
                .resource_mut::<MapGrid>()
                .0
                .damage(desk, grid.get(desk).unwrap().hp);
            assert_eq!(parts(&mut app), 0, "{site:?}");
            app.world_mut().resource_mut::<MapGrid>().0 = grid;
            assert_eq!(parts(&mut app), 1, "{site:?}");
            count += 1;
        }
        assert_eq!(count, 6);
        assert_eq!(traces::desk_model(Location::OFFICE), Some(Files));
    }
}
