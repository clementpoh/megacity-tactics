//! Figure silhouettes, sized for the tactical camera. The front of each model is +Z.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::finishes::Finish;
use super::{AMBER, BLUE, IVORY, Model, ORANGE, STEEL};

const DARK: u32 = 0x24333c;
const FACE: u32 = 0xdba989;
const TEAL: u32 = 0x449681;
const VIOLET: u32 = 0xc98bdf;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Actor {
    Squad,
    Enemy,
    Silt,
    Window,
    Public,
    Staff,
    Press,
}

impl Actor {
    pub(crate) const COMBATANTS: [Self; 4] = [Self::Squad, Self::Enemy, Self::Silt, Self::Window];
    pub(crate) const CIVILIANS: [Self; 3] = [Self::Public, Self::Staff, Self::Press];

    pub(crate) fn mesh(self, accent: Option<u32>) -> Mesh {
        let mut m = Model::default();
        match self {
            Self::Squad => squad(&mut m, accent.unwrap_or(BLUE)),
            Self::Enemy => enemy(&mut m, accent.unwrap_or(0xcd534d)),
            Self::Silt => silt(&mut m, accent.unwrap_or(0x73d6ba)),
            Self::Window => window(&mut m, accent.unwrap_or(VIOLET)),
            Self::Public => person(&mut m, Outfit::Public, accent.unwrap_or(IVORY)),
            Self::Staff => person(&mut m, Outfit::Staff, accent.unwrap_or(IVORY)),
            Self::Press => person(&mut m, Outfit::Press, accent.unwrap_or(IVORY)),
        }
        m.build()
    }
}

fn boots(m: &mut Model, width: f32, colour: u32) {
    for x in [-width, width] {
        m.block([x, -0.275, 0.], [0.13, 0.24, 0.16], colour);
        m.block([x, -0.37, 0.04], [0.15, 0.06, 0.23], DARK);
    }
}

fn squad(m: &mut Model, accent: u32) {
    let enamel = Finish::Paint.colour(accent);
    let lining = Finish::Fabric.colour(DARK);
    let rubber = Finish::Rubber.colour(DARK);
    let trim = Finish::Metal.colour(0x9aa9ac);
    let visor = Finish::Lens.colour(0x5d91ac);

    for side in [-1., 1.] {
        let hip = [side * 0.087, -0.117, -0.012];
        let knee = [side * 0.116, -0.244, 0.038];
        let ankle = [side * 0.126, -0.353, -0.009];
        m.taper(hip, knee, [0.089, 0.069], lining);
        m.taper(knee, ankle, [0.067, 0.053], lining);
        m.rounded(
            [knee[0], -0.231, 0.091],
            [0.133, 0.086, 0.078],
            0.028,
            enamel,
        );
        m.rounded(
            [knee[0], -0.291, 0.072],
            [0.108, 0.104, 0.08],
            0.027,
            enamel,
        );
        m.rounded(
            [ankle[0], -0.374, 0.048],
            [0.148, 0.053, 0.225],
            0.018,
            rubber,
        );
        m.rounded(
            [ankle[0], -0.351, 0.109],
            [0.129, 0.052, 0.106],
            0.019,
            enamel,
        );
        for x in [-0.039, 0., 0.039] {
            m.block([ankle[0] + x, -0.383, 0.157], [0.021, 0.022, 0.022], rubber);
        }

        let shoulder = [side * 0.199, 0.121, -0.023];
        let elbow = [side * 0.239, -0.024, 0.013];
        let hand = [side * 0.202, -0.109, 0.096];
        m.taper(shoulder, elbow, [0.071, 0.055], lining);
        m.taper(elbow, hand, [0.062, 0.043], lining);
        m.rounded_rotated(
            [side * 0.246, -0.046, 0.055],
            [0.103, 0.107, 0.10],
            0.027,
            Quat::from_rotation_x(-0.66),
            enamel,
        );
        m.ball(hand, [0.044, 0.049, 0.041], rubber);
        for (dx, y) in [(-0.023, -0.111), (0., -0.12), (0.023, -0.115)] {
            m.rounded([hand[0] + dx, y, 0.13], [0.017, 0.034, 0.019], 0.006, trim);
        }
        let tilt = Quat::from_rotation_z(-side * 0.34);
        m.rounded_rotated(shoulder, [0.18, 0.145, 0.205], 0.045, tilt, enamel);
        m.rounded_rotated(
            [side * 0.228, 0.072, 0.009],
            [0.145, 0.109, 0.178],
            0.032,
            tilt,
            enamel,
        );
        m.rounded_rotated(
            [side * 0.242, 0.145, -0.024],
            [0.051, 0.055, 0.165],
            0.016,
            tilt,
            IVORY,
        );
        for (y, z) in [(0.024, 0.051), (0.004, 0.053)] {
            m.rounded([side * 0.239, y, z], [0.088, 0.021, 0.032], 0.008, rubber);
        }
        m.rounded(
            [side * 0.135, -0.114, 0.116],
            [0.083, 0.09, 0.074],
            0.016,
            lining,
        );
        m.rounded(
            [side * 0.135, -0.086, 0.153],
            [0.076, 0.039, 0.015],
            0.006,
            trim,
        );
    }

    m.rounded([0., -0.035, -0.025], [0.278, 0.204, 0.227], 0.049, lining);
    for (y, width) in [(-0.076, 0.209), (-0.043, 0.229), (-0.011, 0.25)] {
        m.rounded([0., y, 0.096], [width, 0.03, 0.074], 0.013, enamel);
    }
    m.rounded([0., 0.087, 0.006], [0.344, 0.184, 0.257], 0.063, enamel);
    m.rounded(
        [0., 0.088, 0.129],
        [0.247, 0.106, 0.065],
        0.025,
        Finish::Paint.colour(STEEL),
    );
    m.rounded([0., 0.1, 0.161], [0.118, 0.033, 0.018], 0.007, trim);
    for x in [-0.079, 0.079] {
        m.bolt(
            [x, 0.1, 0.162],
            0.012,
            Quat::from_rotation_x(FRAC_PI_2),
            trim,
        );
    }
    m.panel(
        [
            [-0.11, 0.071, 0.159],
            [-0.046, 0.058, 0.164],
            [-0.054, 0.05, 0.165],
            [-0.107, 0.062, 0.16],
        ],
        trim,
    );
    m.rounded(
        [0., -0.12, 0.03],
        [0.322, 0.049, 0.225],
        0.016,
        Finish::Fabric.colour(0xc2b9a0),
    );
    m.rounded([0., -0.122, 0.146], [0.091, 0.045, 0.029], 0.010, trim);
    m.rounded(
        [0., 0.05, -0.158],
        [0.251, 0.237, 0.127],
        0.037,
        Finish::Paint.colour(STEEL),
    );
    for x in [-0.069, 0.069] {
        m.rounded([x, 0.075, -0.22], [0.068, 0.155, 0.037], 0.016, enamel);
    }

    m.ball([0., 0.255, -0.009], [0.148, 0.151, 0.148], enamel);
    m.rounded([0., 0.245, 0.032], [0.239, 0.176, 0.224], 0.056, enamel);
    m.ball([0., 0.268, 0.128], [0.127, 0.068, 0.062], rubber);
    m.ball([0., 0.278, 0.174], [0.106, 0.041, 0.027], visor);
    m.ball(
        [0., 0.293, 0.193],
        [0.063, 0.009, 0.007],
        Finish::Lens.colour(0xb4dfeb),
    );
    m.rounded(
        [0., 0.36, -0.016],
        [0.063, 0.069, 0.204],
        0.031,
        Finish::Paint.colour(IVORY),
    );
    for side in [-1., 1.] {
        let axis = Quat::from_rotation_z(FRAC_PI_2);
        m.tube([side * 0.138, 0.249, -0.015], 0.057, 0.038, axis, rubber);
        m.tube([side * 0.157, 0.249, -0.015], 0.041, 0.024, axis, trim);
    }
}

fn enemy(m: &mut Model, accent: u32) {
    boots(m, 0.103, STEEL);
    m.ball([0., 0.04, -0.035], [0.212, 0.225, 0.148], 0x6f333c);
    m.ball([0., 0.208, 0.104], [0.128, 0.145, 0.142], accent);
    m.block([0., 0.183, 0.231], [0.162, 0.046, 0.024], DARK);
    for (x, tilt) in [(-0.233, -0.30), (0.233, 0.30)] {
        m.angled_block(
            [x, -0.009, 0.092],
            [0.125, 0.344, 0.156],
            Quat::from_rotation_z(tilt),
            accent,
        );
    }
}

fn silt(m: &mut Model, accent: u32) {
    let hide = Finish::Wet.colour(0x184653);
    let edge = Finish::Wet.colour(0x41675e);
    let shell = [0x2e7f79, 0x4b9b89, 0x3e8b83, 0x2b776f];
    let nodules = Finish::Wet.colour(accent);
    m.ball([0., -0.224, -0.043], [0.219, 0.134, 0.275], hide);
    for (i, (z, width, height)) in [
        (-0.224, 0.105, 0.063),
        (-0.152, 0.16, 0.087),
        (-0.07, 0.202, 0.112),
        (0.024, 0.215, 0.098),
    ]
    .into_iter()
    .enumerate()
    {
        m.ball([0., -0.151, z - 0.014], [width, height, 0.076], edge);
        m.ball(
            [0., -0.13, z],
            [width * 0.96, height, 0.077],
            Finish::Wet.colour(shell[i]),
        );
        m.ball(
            [0., -0.123 + height * 0.87, z - 0.012],
            [width * 0.26, 0.026, 0.046],
            nodules,
        );
        for side in [-1., 1.] {
            m.ball(
                [side * width * 0.57, -0.14 + height * 0.77, z],
                [0.021, 0.013, 0.032],
                nodules,
            );
        }
    }
    m.ball([0., -0.203, 0.174], [0.167, 0.113, 0.128], hide);
    m.ball([0., -0.257, 0.226], [0.139, 0.056, 0.119], edge);
    m.ball([0., -0.231, 0.303], [0.103, 0.025, 0.021], DARK);
    for side in [-1., 1.] {
        let eye = [side * 0.103, -0.148, 0.228];
        m.ball([eye[0], -0.157, 0.18], [0.081, 0.073, 0.074], nodules);
        m.ball(eye, [0.044, 0.037, 0.032], Finish::Lens.colour(AMBER));
        m.ball(
            [eye[0], eye[1], 0.253],
            [0.015, 0.022, 0.012],
            Finish::Lens.colour(DARK),
        );
        for dx in [0.044, 0.087] {
            m.taper(
                [side * dx, -0.227, 0.319],
                [side * (dx - 0.012), -0.259, 0.328],
                [0.011, 0.004],
                IVORY,
            );
        }
        for (z, spread) in [(-0.175, 0.278), (-0.027, 0.352), (0.123, 0.319)] {
            let hip = [side * 0.155, -0.214, z];
            let joint = [side * spread, -0.238, z + 0.009];
            let foot = [side * (spread + 0.02), -0.341, z + 0.094];
            m.taper(hip, joint, [0.051, 0.034], hide);
            m.ball(
                [side * (spread - 0.019), -0.221, z + 0.019],
                [0.063, 0.045, 0.048],
                nodules,
            );
            m.taper(joint, foot, [0.039, 0.017], edge);
            m.taper(
                [foot[0], -0.325, foot[2] - 0.008],
                [foot[0] - side * 0.025, -0.358, foot[2] + 0.052],
                [0.024, 0.005],
                IVORY,
            );
        }
    }
}

fn window(m: &mut Model, accent: u32) {
    let cloth = Finish::Fabric.colour(0x765160);
    let lining = Finish::Fabric.colour(0x513a55);
    let ivory = Finish::Wet.colour(0xd9c4c2);
    boots(m, 0.082, 0x483a56);
    m.rounded([0., -0.052, -0.037], [0.224, 0.22, 0.172], 0.034, lining);
    m.ball([-0.02, 0.081, -0.028], [0.131, 0.127, 0.11], cloth);
    m.panel(
        [
            [-0.125, 0.105, 0.041],
            [-0.025, 0.119, 0.095],
            [-0.045, -0.19, 0.074],
            [-0.138, -0.13, 0.037],
        ],
        cloth,
    );
    m.panel(
        [
            [0.017, 0.124, 0.084],
            [0.099, 0.105, 0.062],
            [0.163, -0.20, 0.038],
            [0.037, -0.126, 0.078],
        ],
        cloth,
    );
    m.panel(
        [
            [0.029, -0.053, 0.09],
            [0.075, -0.064, 0.091],
            [0.109, -0.184, 0.076],
            [0.07, -0.141, 0.081],
        ],
        Finish::Fabric.colour(0xa26c74),
    );
    for (side, reach, lift) in [(-1., 0.397, 0.026), (1., 0.326, -0.04)] {
        let shoulder = [side * 0.104, 0.153, -0.034];
        let elbow = [side * 0.247, 0.17 + lift, -0.041];
        let wrist = [side * reach, -0.037 + lift, 0.11];
        m.taper(shoulder, elbow, [0.071, 0.045], cloth);
        m.panel(
            [
                [elbow[0] * 0.8, elbow[1] + 0.044, 0.001],
                [elbow[0], elbow[1] + 0.04, 0.01],
                [elbow[0] * 1.12, elbow[1] - 0.044, 0.044],
                [elbow[0] * 0.92, elbow[1] - 0.022, 0.034],
            ],
            lining,
        );
        m.ball(elbow, [0.05, 0.048, 0.05], Finish::Wet.colour(accent));
        m.taper(elbow, wrist, [0.045, 0.027], ivory);
        m.ball(wrist, [0.035, 0.044, 0.034], ivory);
        for k in [-1., 0., 1.] {
            let digit = [
                side * (reach + k * 0.024),
                wrist[1] - 0.051,
                0.16 - k * k * 0.013,
            ];
            m.taper(wrist, digit, [0.012, 0.008], ivory);
            m.taper(
                digit,
                [digit[0] - side * 0.006, digit[1] - 0.018, digit[2] + 0.02],
                [0.009, 0.003],
                Finish::Wet.colour(accent),
            );
        }
        let root = [side * 0.066, 0.159, -0.104];
        let curve = [side * 0.162, 0.316 + lift, -0.126];
        m.taper(root, curve, [0.037, 0.027], lining);
        m.taper(
            curve,
            [side * 0.112, 0.439 + lift, -0.037],
            [0.031, 0.004],
            Finish::Wet.colour(accent),
        );
    }
    m.taper(
        [-0.03, 0.131, -0.025],
        [-0.019, 0.272, 0.057],
        [0.072, 0.055],
        lining,
    );
    m.ball([-0.019, 0.294, 0.073], [0.121, 0.151, 0.103], ivory);
    m.ball([-0.019, 0.293, 0.161], [0.105, 0.077, 0.049], DARK);
    m.ball(
        [-0.019, 0.293, 0.2],
        [0.059, 0.05, 0.025],
        Finish::Lens.colour(accent),
    );
    m.ball(
        [-0.019, 0.295, 0.218],
        [0.024, 0.033, 0.014],
        Finish::Lens.colour(DARK),
    );
    m.ball(
        [-0.035, 0.313, 0.226],
        [0.012, 0.01, 0.005],
        Finish::Lens.colour(IVORY),
    );
}

#[derive(Clone, Copy)]
enum Outfit {
    Public,
    Staff,
    Press,
}

fn person(m: &mut Model, role: Outfit, accent: u32) {
    let coat = match role {
        Outfit::Public => 0xa66453,
        Outfit::Staff => TEAL,
        Outfit::Press => 0x3e7297,
    };
    // Civilian markers are anchored lower than combatants.
    boots(m, 0.074, 0x434f5a);
    m.block(
        [0., 0.005, 0.],
        [0.27, 0.319, 0.178],
        Finish::Fabric.colour(coat),
    );
    m.block([0., 0.137, 0.014], [0.289, 0.079, 0.204], accent);
    m.ball([0., 0.255, 0.016], [0.111, 0.116, 0.107], FACE);
    for x in [-0.165, 0.165] {
        m.block(
            [x, -0.011, 0.02],
            [0.071, 0.226, 0.115],
            Finish::Fabric.colour(coat),
        );
    }
    match role {
        Outfit::Public => {
            m.ball([0., 0.322, 0.011], [0.108, 0.072, 0.107], 0x57433e);
            m.block([-0.16, -0.115, 0.084], [0.112, 0.147, 0.17], accent);
        }
        Outfit::Staff => {
            m.block([0., 0.316, 0.036], [0.244, 0.072, 0.233], accent);
            m.ball([0., 0.336, 0.013], [0.115, 0.078, 0.113], TEAL);
            m.block([0.059, 0.052, 0.108], [0.087, 0.099, 0.03], IVORY);
        }
        Outfit::Press => {
            m.block([0., 0.32, -0.019], [0.243, 0.055, 0.207], accent);
            m.block([0., 0.048, 0.164], [0.236, 0.168, 0.20], STEEL);
            m.tube(
                [0.045, 0.065, 0.278],
                0.064,
                0.057,
                Quat::from_rotation_x(FRAC_PI_2),
                ORANGE,
            );
            m.tube(
                [0.045, 0.065, 0.311],
                0.044,
                0.016,
                Quat::from_rotation_x(FRAC_PI_2),
                DARK,
            );
            m.block([0., 0.159, 0.176], [0.107, 0.048, 0.11], accent);
        }
    }
}
