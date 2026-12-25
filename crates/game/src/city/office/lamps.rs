//! Lamps share the lifetime and visibility of the fittings that carry them.
use super::*;

const AMBER: Color = Color::srgb(1., 0.74, 0.43);
const OPAL: Color = Color::srgb(1., 0.89, 0.69);
const AQUA: Color = Color::srgb(0.31, 1., 0.92);

pub(super) struct Lamp {
    at: Vec3,
    colour: Color,
    lumens: f32,
    range: f32,
}

const fn lamp(at: Vec3, colour: Color, lumens: f32, range: f32) -> Lamp {
    Lamp {
        at,
        colour,
        lumens,
        range,
    }
}

impl Lamp {
    pub(super) fn bundle(&self) -> impl Bundle {
        (
            PointLight {
                color: self.colour,
                intensity: self.lumens,
                range: self.range,
                radius: 0.09,
                contact_shadows_enabled: true,
                ..default()
            },
            Transform::from_translation(self.at),
        )
    }
}

// Broad window light with two small pools on the reports at the counter.
pub(super) const DISPATCH: &[Lamp] = &[
    lamp(v(-1.76, 2.67, -0.52), OPAL, 98000., 2.66),
    lamp(v(0., 2.66, -0.46), OPAL, 112000., 2.86),
    lamp(v(1.76, 2.67, -0.52), OPAL, 98000., 2.66),
    lamp(v(-1.91, 1.32, 0.72), AMBER, 14200., 1.32),
    lamp(v(1.91, 1.32, 0.72), AMBER, 14200., 1.32),
];
pub(super) const CARETAKER: &[Lamp] = &[
    lamp(v(0., 2.57, -0.14), OPAL, 150000., 2.83),
    lamp(v(0.56, 1.2, -0.2), AMBER, 22000., 1.4),
];
pub(super) const ARCHIVE: &[Lamp] = &[
    lamp(v(-1.3, 1.9, -1.), OPAL, 52000., 2.2),
    lamp(v(1.3, 1.9, -1.), OPAL, 52000., 2.2),
];
// Bare bulbs on the dug levels, one per bay.
pub(super) const DUG: &[Lamp] = &[lamp(v(0., 2.55, 0.1), AMBER, 70000., 3.)];
pub(super) const WORK: &[Lamp] = &[lamp(v(-1., 1.83, 0.08), AMBER, 129000., 2.74)];

pub(super) const fn restored(room: Room) -> &'static [Lamp] {
    match room {
        Room::Quarters => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(-1.92, 2.03, -0.46), AMBER, 51000., 1.88),
                lamp(v(-0.42, 2.03, -0.46), AMBER, 58000., 1.93),
                lamp(v(0.85, 2.16, 0.09), OPAL, 79000., 2.51),
                lamp(v(1.91, 1.28, -0.42), AMBER, 34500., 1.57),
            ];
            LIGHTS
        }
        Room::Workshop => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(0., 2.17, 0.12), AMBER, 205000., 3.18),
                lamp(v(-1.96, 1.67, 0.06), OPAL, 55000., 1.95),
                lamp(
                    v(2.085, 0.75, 0.98),
                    Color::srgb(1., 0.42, 0.12),
                    56000.,
                    1.84,
                ),
            ];
            LIGHTS
        }
        Room::Laboratory => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(-1.144, 2.11, 0.17), OPAL, 128000., 2.82),
                lamp(v(0., 2.11, 0.17), OPAL, 107000., 2.51),
                lamp(v(1.144, 2.11, 0.17), OPAL, 128000., 2.82),
            ];
            LIGHTS
        }
        Room::Containment => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(-rooms::TANK_X, 1.11, 0.42), AQUA, 146000., 2.73),
                lamp(v(rooms::TANK_X, 1.11, 0.42), AQUA, 146000., 2.73),
                lamp(v(2.055, 2.08, 0.18), OPAL, 41500., 1.92),
            ];
            LIGHTS
        }
    }
}

pub(super) const BRIEFING: &[Lamp] = &[
    lamp(v(0., 2.83, -0.45), OPAL, 127000., 2.85),
    lamp(v(0., 1.64, 0.74), AMBER, 26500., 1.68),
];
pub(super) const INFIRMARY: &[Lamp] = &[
    lamp(
        v(-0.34, 2.19, 0.16),
        Color::srgb(0.8, 1., 0.96),
        128000.,
        2.67,
    ),
    lamp(v(1.48, 1.45, -0.5), OPAL, 26000., 1.59),
];
pub(super) const EVIDENCE: &[Lamp] = &[
    lamp(v(-0.61, 2.19, -0.17), AMBER, 98000., 2.73),
    lamp(v(0.985, 1.42, 0.64), OPAL, 26700., 1.64),
];

// Cold spill on the break and a red warning lamp at the cut.
pub(super) const WRECKED: &[Lamp] = &[
    lamp(
        v(-0.74, 1.77, 0.45),
        Color::srgb(0.64, 0.81, 1.),
        89000.,
        3.2,
    ),
    lamp(
        v(1.84, 2.04, 0.68),
        Color::srgb(1., 0.17, 0.06),
        56000.,
        2.65,
    ),
];
