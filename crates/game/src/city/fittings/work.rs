//! Low furniture on the original prop sockets. Work in plan coordinates so
//! adjacent stations keep their jobs when the service plan turns a quarter turn.
use super::*;
use sim::{
    grid::{GridPos, RoomKind, TileGrid},
    sites::{Building, Wing},
};

pub(super) const PLUM: Paint = GLASS.tint(0x803e66);
const STEEL: Paint = STONE.tint(0x9fb9b9);
pub(super) const OCHRE: Paint = CLAY.tint(0xd28a32);

pub(super) fn prop(site: Location, p: GridPos, grid: &TileGrid) -> Option<Piece> {
    use Area::*;
    let service = site.wing() == Wing::Service;
    let local = site.plan_position(p);
    let (x, y) = local.unwrap_or((i32::from(p.x), i32::from(p.y)));
    let plot = match site.building() {
        Building::Street(l) => l.plot() + l.ring(),
        _ => 0,
    };
    let mix = (x + 2 * y + plot as i32).rem_euclid(3);
    let pair = |a, b| if mix == 0 { b } else { a };
    if let Some(room) = grid.room_at(site, p) {
        return Some(match room {
            RoomKind::Studio => {
                if y.abs() < 4 {
                    Cot
                } else {
                    Kitchen
                }
            }
            RoomKind::Maisonette => {
                if x.abs() > 5 {
                    Cot
                } else if y.abs() > 4 {
                    Sofa
                } else {
                    Tea
                }
            }
            RoomKind::Shared => {
                if y.abs() < 4 {
                    Kitchen
                } else {
                    Sofa
                }
            }
            RoomKind::Produce => Stall,
            RoomKind::Bakery => Baking,
            RoomKind::Textiles => Cloth,
            RoomKind::Ward => Ward,
            RoomKind::Pharmacy => {
                if y.abs() == 2 || y.abs() == 6 {
                    Dispensary
                } else {
                    Seat
                }
            }
            RoomKind::Theatre => {
                if x.abs() == 4 {
                    Theatre
                } else {
                    LaboratoryBench
                }
            }
            RoomKind::Winding => Cable,
            RoomKind::Stamping => {
                if y.abs() == 2 || y.abs() == 6 {
                    Press
                } else {
                    Rollers
                }
            }
            RoomKind::Packing => Pallet,
            RoomKind::Records => Files,
            RoomKind::Clerks => pair(Ledger, Console),
            RoomKind::Registry => pair(Counter, Files),
            RoomKind::Switchgear => Console,
            RoomKind::Metering => Dial,
            RoomKind::Distribution => pair(Cable, Machine),
        });
    }
    Some(match site.area() {
        Hospital if local.is_some() => match y {
            -7..=-5 => Seat,
            -4..=-2 => Dispensary,
            -1..=1 if x > 0 => Theatre,
            -1..=1 => LaboratoryBench,
            _ => Ward,
        },
        Hospital if p.y == 1 => pair(Ward, Dispensary),
        Hospital => pair(Dispensary, Tea),
        Factory if local.is_some() => match y {
            -7..=-5 => Cable,
            -4..=-2 => Press,
            -1..=1 => Rollers,
            _ => Pallet,
        },
        Factory if p.y == 1 => pair(Press, Cable),
        Factory => pair(Pallet, Cable),
        Assembly if local.is_some() && y >= 0 => Seat,
        Assembly => Ledger,
        Concourse => pair(Counter, Tea),
        Archives => pair(Files, Ledger),
        Observatory => pair(Orrery, Dial),
        Control => pair(Dial, Console),
        Substation => pair(Cable, Dial),
        Banking => pair(Counter, Bonds),
        Offices => pair(Ledger, Files),
        Vault => pair(Bonds, Files),
        Reservoir => pair(Dial, Machine),
        Treatment => pair(Machine, LaboratoryBench),
        Aqueduct => pair(Fern, Dial),
        Glasshouse => pair(Fern, Planter),
        Laboratory => pair(LaboratoryBench, Dispensary),
        Beds => pair(CropBed, Pallet),
        Security => pair(Files, Console),
        Detention => pair(Cot, Tea),
        Studio => pair(StudioCamera, Console),
        Transmission => pair(Relay, Console),
        Nave if local.is_some() => Seat,
        Nave => Candles,
        Access => pair(Orrery, Candles),
        Halls => pair(Press, Rollers),
        Tunnels => pair(Machine, Cable),
        Excavation => pair(Pallet, Dial),
        Plaza => pair(Fern, Tea),
        Market if !service => return None, // Pump Street has its own stall assets.
        Market | Shop => {
            if p.y >= 20 {
                Pallet
            } else {
                pair(Stall, Cloth)
            }
        }
        Residence => pair(Sofa, Tea),
    })
}

pub(super) fn bed(m: &mut Batch, surgical: bool) {
    let v = Vec3::new;
    for x in [-0.29, 0.29] {
        for z in [-0.34, 0.34] {
            m.disk(v(x, 0.15, z), 0.066, 0.11, NAVY);
            m.disk(v(x, 0.26, z), 0.033, 0.17, STEEL);
        }
        m.block(v(x, 0.54, 0.), v(0.035, 0.18, 0.72), 0., STEEL);
    }
    m.block(up(0.42), v(0.72, 0.08, 0.95), 0., PLUM);
    m.block(up(0.51), v(0.62, 0.12, 0.93), 0., IVORY);
    m.block(v(0., 0.61, -0.32), v(0.5, 0.087, 0.21), 0., STONE);
    m.block(
        v(0., 0.585, 0.13),
        v(0.57, 0.052, 0.59),
        0.,
        if surgical { COPPER } else { ward::MINT },
    );
    m.block(v(0., 0.62, 0.32), v(0.58, 0.024, 0.07), 0., IVORY);
    let arm = v(0.41, 0., -0.2);
    m.disk(arm + up(0.15), 0.028, 0.84, STEEL);
    if surgical {
        m.beam(arm + up(0.98), up(0.98), 0.04, STEEL);
        m.drum(up(0.87), 0.21, 0.11, 0.11, 12, IVORY);
        m.ring(up(0.86), 0.21, 0.04, 0.032, BRASS);
    } else {
        ward::bed_ends(m);
        m.block(arm + v(-0.064, 0.89, 0.), v(0.17, 0.21, 0.075), 0., GLASS);
        m.block(arm + v(-0.064, 0.91, 0.), v(0.175, 0.069, 0.08), 0., IVORY);
    }
}
pub(super) fn conveyor(m: &mut Batch, moving: &mut Batch, pressing: bool) {
    let v = Vec3::new;
    m.block(up(0.365), v(0.96, 0.42, 0.68), 0., NAVY);
    for s in [-1., 1.] {
        m.block(v(0., 0.54, s * 0.34), v(1., 0.12, 0.068), 0., OCHRE);
        for x in [-0.36, -0.12, 0.12, 0.36] {
            m.block(v(x, 0.36, s * 0.343), v(0.12, 0.12, 0.018), 0., STEEL);
        }
    }
    for i in 0..8 {
        let x = i as f32 * 0.125 - 0.4375;
        m.beam(v(x, 0.589, -0.29), v(x, 0.589, 0.29), 0.094, STEEL);
    }
    if pressing {
        for z in [-0.399, 0.399] {
            m.block(v(0., 0.57, z), v(0.32, 0.83, 0.12), 0., OCHRE);
        }
        m.block(up(0.947), v(0.46, 0.13, 0.93), 0., OCHRE);
        moving.disk(up(0.75), 0.12, 0.19, STEEL);
        moving.disk(up(0.715), 0.23, 0.066, NAVY);
    } else {
        moving.block(up(0.713), v(0.38, 0.156, 0.33), 0., CLAY);
        moving.block(up(0.798), v(0.18, 0.018, 0.12), 0., IVORY);
    }
}
pub(super) fn reel(m: &mut Batch) {
    for h in [0.15, 0.7] {
        m.disk(up(h), 0.446, 0.072, OCHRE);
    }
    for i in 0..6 {
        m.disk(
            up(0.222 + i as f32 * 0.08),
            0.36,
            0.072,
            if i == 4 { COPPER } else { NAVY },
        );
    }
    m.disk(up(0.773), 0.16, 0.042, STEEL);
    m.disk(up(0.816), 0.084, 0.007, NAVY);
}
pub(super) fn freight(m: &mut Batch) {
    let v = Vec3::new;
    for x in [-0.36, 0., 0.36] {
        m.block(v(x, 0.22, 0.), v(0.18, 0.14, 0.93), 0., OAK);
    }
    for z in [-0.215, 0.215] {
        m.block(v(0., 0.49, z), v(0.89, 0.41, 0.39), 0., SHADE);
        for x in [-0.26, 0.26] {
            m.block(v(x, 0.49, z), v(0.062, 0.43, 0.405), 0., NAVY);
        }
        m.block(v(0., 0.7, z), v(0.22, 0.014, 0.13), z, IVORY);
    }
}

// Both bases provide the same centred socket. All attachments use coordinates
// relative to that surface and are baked into the same mesh as their base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Top {
    Monitor,
    Register,
    Ledger,
    Bottles,
    Microscope,
    Bread,
    Bolts,
    Kitchen,
    Tea,
    Orrery,
    Dial,
    Bonds,
    Files,
    Camera,
    Relay,
    Candles,
}

pub(super) const TOP: f32 = 0.5925;
pub(super) const CABINET: f32 = 0.688;

pub(super) fn cabinet(m: &mut Batch, attachment: Top, body: Paint) {
    let v = Vec3::new;
    m.block(up(0.38), v(0.84, 0.46, 0.68), 0., body);
    for h in [0.24, 0.57] {
        m.block(up(h), v(0.88, 0.042, 0.72), 0., BRASS);
    }
    m.block(up(CABINET - 0.04), v(0.97, 0.08, 0.84), 0., IVORY);
    attach(m, attachment, up(CABINET));
}

pub(super) fn bench(m: &mut Batch, attachment: Top, trim: Paint) {
    let v = Vec3::new;
    m.block(up(0.34), v(0.84, 0.38, 0.71), 0., NAVY);
    m.block(up(0.47), v(0.86, 0.068, 0.73), 0., trim);
    m.block(up(0.56), v(0.94, 0.065, 0.84), 0., STONE);
    attach(m, attachment, up(TOP));
}

fn attach(m: &mut Batch, kind: Top, top: Vec3) {
    use Top::*;
    let v = Vec3::new;
    match kind {
        Monitor | Register | Ledger => {
            let monitor = kind == Monitor;
            m.block(
                top + v(-0.17, 0.021, 0.12),
                v(0.37, 0.042, 0.27),
                0.21,
                if monitor { NAVY } else { STONE },
            );
            if monitor {
                m.block(top + v(0., 0.115, -0.24), v(0.66, 0.23, 0.103), 0., NAVY);
                m.block(top + v(0., 0.132, -0.18), v(0.59, 0.143, 0.021), 0., WATER);
            } else if kind == Ledger {
                m.disk(top + v(0.29, 0., 0.16), 0.062, 0.24, BRASS);
                m.block(top + v(0.29, 0.23, 0.13), v(0.26, 0.084, 0.17), 0., JADE);
                for i in 0..4 {
                    m.block(
                        top + v(-0.16, 0.045, -0.005 + i as f32 * 0.074),
                        v(0.22, 0.009, 0.012),
                        0.,
                        NAVY,
                    );
                }
            } else {
                m.disk(top + v(0.28, 0., -0.13), 0.025, 0.14, BRASS);
                m.drum(top + v(0.28, 0.14, -0.13), 0.13, 0.073, 0.078, 10, JADE);
            }
        }
        Bottles | Microscope => {
            for row in 0..2 {
                for i in 0..if kind == Bottles { 4 } else { 2 } {
                    let p = top + v(i as f32 * 0.205 - 0.31, 0., row as f32 * 0.32 - 0.16);
                    let h = 0.14 + 0.09 * row as f32;
                    m.disk(p, 0.079, h, [COPPER, PLUM, GLASS, CLAY][i]);
                    m.disk(p + up(0.062), 0.082, 0.042, IVORY);
                    m.disk(p + up(h), 0.061, 0.038, BRASS);
                }
            }
            if kind == Microscope {
                let q = top + v(0.23, 0., 0.);
                m.disk(q, 0.178, 0.049, PLUM);
                m.beam(q + v(0., 0.035, -0.13), q + v(0., 0.31, -0.07), 0.07, NAVY);
                m.beam(q + v(0., 0.39, -0.13), q + v(0., 0.14, 0.09), 0.11, STEEL);
            }
        }
        Bread | Bolts => {
            for i in 0..4 {
                let p = top + v(i as f32 * 0.211 - 0.32, 0., 0.);
                if kind == Bread {
                    m.block(p + up(0.081), v(0.176, 0.16, 0.64), 0., OCHRE);
                    for z in [-0.19, 0., 0.19] {
                        m.block(p + v(0., 0.164, z), v(0.139, 0.015, 0.035), 0.44, STONE);
                    }
                } else {
                    let h = 0.22 + i as f32 * 0.051;
                    m.disk(
                        p + v(0., 0., -0.18),
                        0.102,
                        h,
                        [PLUM, GLASS, CLAY, COPPER][i],
                    );
                    m.disk(p + v(0., h, -0.18), 0.047, 0.017, STONE);
                    m.block(
                        p + v(0., 0.03, 0.22),
                        v(0.18, 0.06, 0.31),
                        0.,
                        [GLASS, CLAY, COPPER, PLUM][i],
                    );
                }
            }
        }
        Kitchen | Tea => {
            m.block(
                top + up(0.013),
                v(0.79, 0.026, 0.62),
                0.,
                if kind == Kitchen { NAVY } else { COPPER },
            );
            m.disk(top + v(-0.16, 0.026, 0.), 0.202, 0.036, IVORY);
            if kind == Kitchen {
                m.disk(top + v(-0.16, 0.063, 0.), 0.164, 0.16, CLAY);
                m.disk(top + v(-0.16, 0.225, 0.), 0.18, 0.032, STEEL);
                m.disk(top + v(-0.16, 0.258, 0.), 0.046, 0.05, OAK);
            } else {
                // Three quarters of toast, cutlery and a trail of crumbs.
                for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.)] {
                    m.block(
                        top + v(-0.16 + x * 0.051, 0.083, z * 0.051),
                        v(0.095, 0.042, 0.095),
                        0.,
                        OCHRE,
                    );
                }
                for i in 0..3 {
                    m.disk(
                        top + v(-0.116 + i as f32 * 0.027, 0.062, 0.051 + i as f32 * 0.03),
                        0.012,
                        0.012,
                        OAK,
                    );
                }
                m.block(top + v(0.06, 0.036, 0.), v(0.021, 0.019, 0.39), 0., STEEL);
            }
            for z in [-0.15, 0.15] {
                let cup = top + v(0.21, 0.026, z);
                m.disk(cup, 0.093, 0.15, IVORY);
                m.disk(cup + up(0.151), 0.074, 0.008, OAK);
                m.block(cup + v(0.115, 0.087, 0.), v(0.074, 0.052, 0.04), 0., IVORY);
            }
        }
        Orrery | Dial => {
            m.disk(top, 0.36, 0.076, NAVY);
            m.ring(top + up(0.08), 0.34, 0.034, 0.033, BRASS);
            if kind == Dial {
                for i in 0..9 {
                    let a = 0.91 + i as f32 * 0.55;
                    m.block(
                        top + up(0.088) + radial(a) * 0.25,
                        v(0.026, 0.018, 0.083),
                        a,
                        IVORY,
                    );
                }
                m.beam(top + up(0.117), top + v(-0.18, 0.117, -0.18), 0.043, LIGHT);
            } else {
                m.disk(top + up(0.081), 0.048, 0.26, BRASS);
                m.drum(top + up(0.29), 0.131, 0.082, 0.117, 10, SUN);
                for i in 0..3 {
                    let p = radial(i as f32 * 2.1) * 0.301 + top + up(0.25);
                    m.beam(top + up(0.21), p, 0.021, BRASS);
                    m.disk(p, 0.079, 0.082, [COPPER, CLAY, STEEL][i]);
                }
            }
        }
        Bonds | Files => {
            for i in 0..3 {
                let p = top + v(i as f32 * 0.28 - 0.28, 0., 0.);
                if kind == Bonds {
                    m.block(p + up(0.12), v(0.24, 0.24, 0.56), 0., NAVY);
                    m.block(p + up(0.13), v(0.26, 0.25, 0.08), 0., BRASS);
                    m.disk(p + up(0.256), 0.067, 0.019, RED);
                } else {
                    for j in 0..=i + 1 {
                        m.block(
                            p + up(j as f32 * 0.057 + 0.029),
                            v(0.229, 0.055, 0.41),
                            0.07 * j as f32,
                            [SHADE, IVORY, COPPER, STONE][j],
                        );
                    }
                }
            }
        }
        Camera => {
            m.disk(top, 0.14, 0.16, NAVY);
            m.block(top + up(0.25), v(0.38, 0.22, 0.43), 0., NAVY);
            m.block(top + v(0., 0.26, 0.28), v(0.25, 0.18, 0.15), 0., GLASS);
            m.block(top + v(0., 0.26, 0.36), v(0.19, 0.13, 0.02), 0., WATER);
            m.disk(top + up(0.36), 0.069, 0.046, CLAY);
        }
        Relay | Candles => {
            for i in 0..7 {
                let p = top + radial(i as f32 * 0.9) * 0.29;
                let h = 0.13 + 0.079 * (i % 4) as f32;
                m.disk(p, 0.065, h, if kind == Relay { NAVY } else { IVORY });
                m.disk(
                    p + up(h),
                    0.049,
                    0.052,
                    if kind == Relay { WATER } else { LIGHT },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_attachment_meets_the_worktop_and_fits_on_both_bases() {
        use Top::*;
        for top in [
            Monitor, Register, Ledger, Bottles, Microscope, Bread, Bolts, Kitchen, Tea, Orrery,
            Dial, Bonds, Files, Camera, Relay, Candles,
        ] {
            let mut m = Batch::enamel();
            attach(&mut m, top, Vec3::ZERO);
            let mesh = m.mesh();
            let vertices = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let mut bottom = f32::INFINITY;
            for &[x, y, z] in vertices {
                assert!(
                    x.abs() <= 0.47 && z.abs() <= 0.42 && y <= 0.65,
                    "{top:?} {x} {y} {z}"
                );
                bottom = bottom.min(y);
            }
            assert!(bottom.abs() <= 0.005, "{top:?} {bottom}");
        }
    }
}
