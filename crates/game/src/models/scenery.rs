//! The environment kit. Models share a one-tile footprint and sit at the level's base.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;
use sim::grid::{EmbeddedSystem, GridPos, MapPart};
use sim::prototype_map::{STATION_X, STATION_Y, WATER_MONOPOLY};

use super::finishes::Finish;
use super::{AMBER, BLUE, IVORY, Model, ORANGE, STEEL};
use crate::{Look, Shade, Shape};

const WOOD: u32 = 0x8d5941;
const WOOD_LIGHT: u32 = 0xbe8759;
const CONCRETE: u32 = 0xa4a89a;
const TEAL: u32 = 0x468f81;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Utility {
    Water,
    Power,
    Gas,
}

impl From<EmbeddedSystem> for Utility {
    fn from(system: EmbeddedSystem) -> Self {
        match system {
            EmbeddedSystem::WaterMain => Self::Water,
            EmbeddedSystem::PowerConduit => Self::Power,
            EmbeddedSystem::GasLine => Self::Gas,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scenery {
    Paving,
    Deck,
    DeckRim,
    Boards,
    Stairs,
    Wall,
    Stall,
    StallTeal,
    StationWall,
    Pump,
    Rubble,
    Utility(Utility),
    BrokenUtility(Utility),
}

impl Scenery {
    pub(crate) const ALL: [Self; 17] = [
        Self::Paving,
        Self::Deck,
        Self::DeckRim,
        Self::Boards,
        Self::Stairs,
        Self::Wall,
        Self::Stall,
        Self::StallTeal,
        Self::StationWall,
        Self::Pump,
        Self::Rubble,
        Self::Utility(Utility::Water),
        Self::Utility(Utility::Power),
        Self::Utility(Utility::Gas),
        Self::BrokenUtility(Utility::Water),
        Self::BrokenUtility(Utility::Power),
        Self::BrokenUtility(Utility::Gas),
    ];

    pub(crate) fn for_cell(look: Look, pos: GridPos, original: Option<&MapPart>) -> Option<Self> {
        Some(match look {
            Look::Part(_, Shade::WaterMain) => Self::Utility(Utility::Water),
            Look::Part(_, Shade::PowerConduit) => Self::Utility(Utility::Power),
            Look::Part(_, Shade::GasLine) => Self::Utility(Utility::Gas),
            Look::Part(_, Shade::Rubble) => original
                .and_then(|part| part.embedded)
                .map_or(Self::Rubble, |embedded| {
                    Self::BrokenUtility(embedded.system.into())
                }),
            Look::Part(_, Shade::Stairs) => Self::Stairs,
            Look::Part(_, Shade::WoodFloor) => Self::Boards,
            Look::Part(_, Shade::Floor) if pos.z != 0 => {
                if (u32::from(pos.x) + u32::from(pos.z)).is_multiple_of(4) {
                    Self::DeckRim
                } else {
                    Self::Deck
                }
            }
            Look::Part(_, Shade::Floor) => Self::Paving,
            Look::Part(Shape::Low, Shade::Wood) => {
                if (u32::from(pos.x) + u32::from(pos.y)).is_multiple_of(2) {
                    Self::Stall
                } else {
                    Self::StallTeal
                }
            }
            Look::Part(Shape::Block, Shade::Wall)
                if pos.z == 0
                    && STATION_X.contains(&pos.x)
                    && STATION_Y.contains(&pos.y)
                    && original.is_some_and(|part| part.owner == Some(WATER_MONOPOLY)) =>
            {
                if (u32::from(pos.x) + u32::from(pos.y)).is_multiple_of(4) {
                    Self::Pump
                } else {
                    Self::StationWall
                }
            }
            Look::Part(Shape::Block, Shade::Wall) => Self::Wall,
            _ => return None,
        })
    }

    pub(crate) fn mesh(self) -> Mesh {
        let mut m = Model::default();
        match self {
            Self::Paving => {
                m.block([0., 0.093, 0.], [1., 0.186, 1.], 0x889287);
                m.block([0., 0.135, 0.], [0.979, 0.13, 0.979], 0xc1c4b0);
            }
            Self::Deck | Self::DeckRim => {
                let trim = if self == Self::DeckRim { TEAL } else { STEEL };
                m.block([0., 0.072, 0.], [1., 0.144, 1.], trim);
                m.block([0., 0.141, 0.], [0.975, 0.118, 0.975], IVORY);
                if self == Self::DeckRim {
                    m.block([-0.39, 0.199, 0.], [0.032, 0.006, 0.98], TEAL);
                }
            }
            Self::Boards => {
                m.block([0., 0.088, 0.], [1., 0.176, 1.], WOOD);
                for (x, colour) in [(-0.33, WOOD_LIGHT), (0., 0xa9704e), (0.33, 0xc28a61)] {
                    m.block([x, 0.152, 0.], [0.319, 0.096, 0.987], colour);
                }
            }
            Self::Stairs => {
                for i in 0..5 {
                    let height = 0.24 + i as f32 * 0.17;
                    let x = -0.4 + i as f32 * 0.2;
                    m.block([x, height / 2., 0.], [0.199, height, 0.92], STEEL);
                    m.block(
                        [x, height, 0.],
                        [0.2, 0.045, 0.94],
                        if i == 4 { AMBER } else { IVORY },
                    );
                }
            }
            Self::Wall => wall(&mut m, CONCRETE, 0x697b77, 0.94),
            Self::StationWall => wall(&mut m, TEAL, STEEL, 0.94),
            Self::Pump => pump(&mut m),
            Self::Stall => stall(&mut m, 0xdc775b),
            Self::StallTeal => stall(&mut m, TEAL),
            Self::Rubble => rubble(&mut m),
            Self::Utility(kind) => utility(&mut m, kind),
            Self::BrokenUtility(kind) => broken_utility(&mut m, kind),
        }
        m.build()
    }
}

fn wall(m: &mut Model, body: u32, footing: u32, height: f32) {
    let cap_height = 0.07;
    let body_height = height - cap_height;
    m.block([0., body_height / 2., 0.], [0.985, body_height, 0.87], body);
    m.block([0., 0.12, 0.], [0.993, 0.24, 0.93], footing);
    m.block(
        [0., height - cap_height / 2., 0.],
        [0.996, cap_height, 0.925],
        IVORY,
    );
}

fn stall(m: &mut Model, canvas: u32) {
    m.block([0., 0.098, 0.], [0.99, 0.196, 0.99], WOOD_LIGHT);
    m.block([0., 0.34, 0.], [0.76, 0.30, 0.57], WOOD);
    m.block([0., 0.49, 0.03], [0.83, 0.08, 0.63], WOOD_LIGHT);
    for x in [-0.34, 0.34] {
        for z in [-0.24, 0.24] {
            m.block([x, 0.64, z], [0.045, 0.34, 0.045], WOOD);
        }
    }
    for (i, x) in [-0.36, -0.18, 0., 0.18, 0.36].into_iter().enumerate() {
        let slope = Quat::from_rotation_x(0.16);
        let stripe = if i % 2 == 0 { canvas } else { IVORY };
        m.angled_block([x, 0.804, 0.], [0.18, 0.026, 0.67], slope, stripe);
        m.block([x, 0.716, 0.33], [0.18, 0.10, 0.023], stripe);
    }
    for (x, z, colour) in [
        (-0.23, 0.07, ORANGE),
        (0., 0.09, TEAL),
        (0.23, 0.08, 0xc75543),
    ] {
        m.block([x, 0.545, z], [0.19, 0.047, 0.25], STEEL);
        for dx in [-0.045, 0.045] {
            for dz in [-0.055, 0.055] {
                m.ball([x + dx, 0.588, z + dz], [0.045, 0.043, 0.045], colour);
            }
        }
    }
    m.block([0.27, 0.279, -0.375], [0.33, 0.17, 0.21], WOOD_LIGHT);
    for (x, colour) in [(0.17, 0x7eb26d), (0.26, ORANGE), (0.35, 0xc75543)] {
        m.ball([x, 0.372, -0.377], [0.051, 0.047, 0.053], colour);
    }
}

fn pump(m: &mut Model) {
    let enamel = Finish::Paint.colour(TEAL);
    let cast = Finish::Metal.colour(0x778d8d);
    let rubber = Finish::Rubber.colour(STEEL);
    let motor_axis = Quat::from_rotation_x(FRAC_PI_2);
    m.rounded([0., 0.15, 0.], [0.98, 0.30, 0.96], 0.041, cast);
    m.rounded([0., 0.345, 0.], [0.847, 0.193, 0.81], 0.04, rubber);
    m.rounded([0., 0.55, 0.], [0.83, 0.61, 0.62], 0.13, enamel);
    for side in [-1., 1.] {
        let flange_axis = Quat::from_rotation_x(side * FRAC_PI_2);
        m.tube([0., 0.58, side * 0.286], 0.293, 0.225, motor_axis, cast);
        for z in [0.272, 0.31, 0.348] {
            m.tube([0., 0.58, side * z], 0.30, 0.021, motor_axis, enamel);
        }
        flange(m, [0., 0.58, side * 0.402], 0.278, flange_axis, 0x788f89);
        m.tube(
            [0., 0.58, side * 0.447],
            0.176,
            0.052,
            motor_axis,
            Finish::Paint.colour(BLUE),
        );
        m.tube([0., 0.58, side * 0.472], 0.113, 0.029, motor_axis, rubber);
        for x in [-0.367, 0.367] {
            m.bolt(
                [x, 0.447, side * 0.36],
                0.031,
                Quat::IDENTITY,
                Finish::Metal.colour(IVORY),
            );
            m.rounded(
                [x * 0.94, 0.57, side * 0.24],
                [0.075, 0.29, 0.16],
                0.025,
                enamel,
            );
        }
    }
    m.rounded(
        [0., 0.867, 0.],
        [0.533, 0.194, 0.438],
        0.064,
        Finish::Paint.colour(IVORY),
    );
    m.rounded([0., 0.962, 0.], [0.33, 0.045, 0.267], 0.021, enamel);
    inspection_plate(m, [0.196, 0.951, 0.058], 0x3e7775);
    for (x, colour) in [(-0.081, 0x83d6aa), (0.025, 0x244e4a), (0.112, AMBER)] {
        m.ball(
            [x, 0.984, -0.022],
            [0.026, 0.013, 0.027],
            Finish::Lens.colour(colour),
        );
    }
}

fn flange(m: &mut Model, centre: [f32; 3], radius: f32, rotation: Quat, finish: u32) {
    let centre = Vec3::from_array(centre);
    m.tube(
        centre.to_array(),
        radius * 0.96,
        0.074,
        rotation,
        Finish::Rubber.colour(0x313d44),
    );
    m.tube(
        centre.to_array(),
        radius,
        0.049,
        rotation,
        Finish::Metal.colour(finish),
    );
    m.tube(
        centre.to_array(),
        radius * 0.77,
        0.062,
        rotation,
        Finish::Metal.colour(STEEL),
    );
    for i in 0..8 {
        let angle = TAU * i as f32 / 8.0;
        let (sin, cos) = angle.sin_cos();
        let bolt = Vec3::new(cos * radius * 0.86, 0.032, sin * radius * 0.86);
        m.bolt(
            (centre + rotation * bolt).to_array(),
            radius * 0.095,
            rotation,
            Finish::Metal.colour(IVORY),
        );
    }
}

fn rubble(m: &mut Model) {
    m.block([0., 0.072, 0.], [0.98, 0.144, 0.98], 0x686f66);
    for (x, z, yaw, colour) in [
        (-0.29, 0.11, 0.30, CONCRETE),
        (0.23, 0.19, 0.53, 0x888f83),
        (-0.08, -0.20, -0.43, IVORY),
        (0.29, -0.22, 0.23, STEEL),
    ] {
        m.angled_block(
            [x, 0.17, z],
            [0.24, 0.14, 0.23],
            Quat::from_euler(EulerRot::YXZ, yaw, 0.2, 0.13),
            colour,
        );
    }
}

impl Utility {
    fn colour(self) -> u32 {
        match self {
            Self::Water => BLUE,
            Self::Power => AMBER,
            Self::Gas => ORANGE,
        }
    }
}

fn utility(m: &mut Model, kind: Utility) {
    let enamel = Finish::Paint.colour(kind.colour());
    let cast = Finish::Metal.colour(0x839498);
    let across = Quat::from_rotation_z(FRAC_PI_2);
    // A shallow central partition leaves each side open so the fittings have real depth.
    m.rounded([0., 0.123, 0.], [0.99, 0.246, 0.93], 0.056, cast);
    m.rounded(
        [0., 0.459, 0.],
        [0.981, 0.661, 0.36],
        0.055,
        Finish::Paint.colour(STEEL),
    );
    for (x, rotation) in [(-0.423, -0.10), (0.423, 0.10)] {
        m.rounded_rotated(
            [x, 0.461, 0.],
            [0.147, 0.49, 0.81],
            0.036,
            Quat::from_rotation_z(rotation),
            cast,
        );
    }
    m.rounded(
        [0., 0.737, 0.],
        [0.985, 0.118, 0.833],
        0.047,
        Finish::Paint.colour(IVORY),
    );
    m.rounded([0., 0.796, 0.], [0.847, 0.056, 0.41], 0.024, enamel);
    inspection_plate(m, [-0.315, 0.817, 0.093], kind.colour());
    for x in [-0.408, 0.408] {
        for z in [-0.31, 0.31] {
            m.bolt(
                [x, 0.791, z],
                0.026,
                Quat::IDENTITY,
                Finish::Metal.colour(0xbac2bf),
            );
        }
    }
    // Two irregular wear marks expose the casing along the service edge.
    m.panel(
        [
            [0.232, 0.825, 0.151],
            [0.359, 0.825, 0.151],
            [0.308, 0.827, 0.173],
            [0.259, 0.826, 0.169],
        ],
        Finish::Metal.colour(0xc9c5b5),
    );
    m.panel(
        [
            [-0.214, 0.825, -0.182],
            [-0.147, 0.825, -0.185],
            [-0.157, 0.827, -0.165],
            [-0.182, 0.826, -0.171],
        ],
        Finish::Metal.colour(0xe2ddd0),
    );
    for side in [-1., 1.] {
        let z = side * 0.325;
        match kind {
            Utility::Water => {
                m.tube([0., 0.515, z], 0.118, 0.955, across, enamel);
                for (x, yaw) in [(-0.293, -FRAC_PI_2), (0.293, FRAC_PI_2)] {
                    flange(
                        m,
                        [x, 0.515, z],
                        0.161,
                        Quat::from_rotation_z(yaw),
                        0x7ea6ad,
                    );
                }
                m.rounded([0., 0.365, z], [0.217, 0.159, 0.243], 0.041, STEEL);
            }
            Utility::Power => {
                m.rounded([0., 0.515, z], [0.794, 0.239, 0.22], 0.042, enamel);
                m.rounded(
                    [0., 0.514, side * 0.427],
                    [0.632, 0.174, 0.049],
                    0.015,
                    STEEL,
                );
                for (i, x) in [-0.253, -0.156, -0.059, 0.038, 0.135, 0.232]
                    .into_iter()
                    .enumerate()
                {
                    let tilt = Quat::from_rotation_z(-0.33);
                    let tint = if i < 4 { AMBER } else { 0xa88145 };
                    m.rounded_rotated(
                        [x, 0.526, side * 0.447],
                        [0.051, 0.143, 0.028],
                        0.011,
                        tilt,
                        Finish::Paint.colour(tint),
                    );
                }
                m.rounded(
                    [0., 0.379, side * 0.398],
                    [0.39, 0.036, 0.096],
                    0.014,
                    0xbb9261,
                );
            }
            Utility::Gas => {
                for y in [0.454, 0.583] {
                    m.tube([0., y, z + side * 0.052], 0.051, 0.942, across, enamel);
                    for x in [-0.268, 0.268] {
                        m.tube(
                            [x, y, z + side * 0.052],
                            0.075,
                            0.075,
                            across,
                            Finish::Rubber.colour(0x59483d),
                        );
                        m.tube(
                            [x, y, z + side * 0.052],
                            0.077,
                            0.031,
                            across,
                            Finish::Metal.colour(IVORY),
                        );
                    }
                }
                m.rounded(
                    [0.063, 0.516, side * 0.388],
                    [0.103, 0.196, 0.151],
                    0.034,
                    enamel,
                );
            }
        }
    }
    match kind {
        Utility::Water => valve(m),
        Utility::Power => {
            m.rounded([0., 0.85, 0.], [0.55, 0.104, 0.265], 0.029, STEEL);
            for x in [-0.167, 0., 0.167] {
                m.rounded([x, 0.903, 0.], [0.078, 0.046, 0.192], 0.018, AMBER);
            }
        }
        Utility::Gas => {
            m.tube([0.047, 0.836, 0.], 0.065, 0.125, Quat::IDENTITY, cast);
            m.tube([0.047, 0.913, 0.], 0.11, 0.05, Quat::IDENTITY, enamel);
            m.tube(
                [0.047, 0.938, 0.],
                0.08,
                0.027,
                Quat::IDENTITY,
                Finish::Lens.colour(IVORY),
            );
            m.rounded([0.065, 0.952, -0.012], [0.076, 0.01, 0.017], 0.004, STEEL);
        }
    }
}

fn valve(m: &mut Model) {
    m.tube([0., 0.858, 0.], 0.066, 0.155, Quat::IDENTITY, STEEL);
    let wheel = Torus::new(0.112, 0.173)
        .mesh()
        .major_resolution(28)
        .minor_resolution(12)
        .build();
    m.coloured_mesh(wheel, [0., 0.949, 0.], Finish::Paint.colour(BLUE));
    for angle in [0., TAU / 3.0, 2.0 * TAU / 3.0] {
        let rotation = Quat::from_rotation_y(angle);
        let centre = Vec3::new(0., 0.949, 0.) + rotation * (Vec3::X * 0.076);
        m.rounded_rotated(
            centre.to_array(),
            [0.155, 0.035, 0.039],
            0.012,
            rotation,
            Finish::Paint.colour(BLUE),
        );
    }
    m.bolt(
        [0., 0.962, 0.],
        0.038,
        Quat::IDENTITY,
        Finish::Metal.colour(IVORY),
    );
}

// The plate reads as an inspection tag from above, with rivets and stamped lines.
fn inspection_plate(m: &mut Model, [x, y, z]: [f32; 3], colour: u32) {
    m.rounded(
        [x, y, z],
        [0.181, 0.021, 0.109],
        0.007,
        Finish::Metal.colour(0xbcc8bd),
    );
    m.rounded(
        [x - 0.012, y + 0.011, z],
        [0.109, 0.005, 0.072],
        0.002,
        Finish::Paint.colour(0x293e47),
    );
    m.block([x - 0.042, y + 0.015, z], [0.019, 0.004, 0.052], colour);
    for (dz, width) in [(-0.021, 0.046), (0., 0.035), (0.021, 0.046)] {
        m.block([x + 0.006, y + 0.015, z + dz], [width, 0.004, 0.006], IVORY);
    }
    for dx in [-0.074, 0.074] {
        m.bolt(
            [x + dx, y + 0.01, z],
            0.009,
            Quat::IDENTITY,
            Finish::Metal.colour(0x394a4a),
        );
    }
}

fn broken_utility(m: &mut Model, kind: Utility) {
    rubble(m);
    for side in [-1., 1.] {
        let x = side * 0.281;
        let lift = side * 0.26;
        let toward_break = Quat::from_rotation_z(side * FRAC_PI_2 + lift);
        let colour = kind.colour();
        match kind {
            Utility::Water => {
                m.split_pipe([x, 0.232, 0.031], 0.105, 0.302, toward_break, colour);
                m.tube(
                    [side * 0.365, 0.251, 0.031],
                    0.124,
                    0.045,
                    toward_break,
                    STEEL,
                );
            }
            Utility::Power => {
                let tilt = Quat::from_rotation_z(lift);
                for z in [-0.062, 0.112] {
                    m.rounded_rotated([x, 0.258, z], [0.279, 0.083, 0.055], 0.011, tilt, colour);
                    m.angled_block(
                        [side * 0.173, 0.31, z],
                        [0.137, 0.026, 0.045],
                        Quat::from_rotation_z(lift - side * 0.67),
                        Finish::Metal.colour(0xc0bab2),
                    );
                }
                for (z, y, sheath) in [
                    (-0.019, 0.28, STEEL),
                    (0.028, 0.315, 0x9a533c),
                    (0.073, 0.294, 0x556e69),
                ] {
                    let joint = [side * 0.116, y, z];
                    let tip = [side * 0.037, y + 0.052, z * 1.53];
                    m.taper(
                        [side * 0.34, 0.22, z],
                        joint,
                        [0.018, 0.014],
                        Finish::Rubber.colour(sheath),
                    );
                    m.taper(joint, tip, [0.015, 0.009], Finish::Metal.colour(0xd69664));
                }
            }
            Utility::Gas => {
                for z in [-0.074, 0.092] {
                    m.split_pipe([x, 0.208, z], 0.056, 0.29, toward_break, colour);
                    m.tube([side * 0.361, 0.219, z], 0.069, 0.042, toward_break, IVORY);
                }
            }
        }
    }
}
