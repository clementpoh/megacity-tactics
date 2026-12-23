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
    lamp(v(-2.58, 2.67, -0.52), OPAL, 98000., 2.66),
    lamp(v(0., 2.66, -0.46), OPAL, 112000., 2.86),
    lamp(v(2.62, 2.67, -0.52), OPAL, 98000., 2.66),
    lamp(v(-2.19, 1.32, 0.72), AMBER, 14200., 1.32),
    lamp(v(2.19, 1.32, 0.72), AMBER, 14200., 1.32),
];
pub(super) const ARCHIVE: &[Lamp] = &[lamp(v(0., 2.57, -0.14), OPAL, 184000., 2.83)];
pub(super) const WORK: &[Lamp] = &[lamp(v(-1., 1.83, 0.08), AMBER, 129000., 2.74)];

pub(super) const fn restored(room: Room) -> &'static [Lamp] {
    match room {
        Room::Quarters => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(-2.64, 2.03, -0.46), AMBER, 51000., 1.88),
                lamp(v(-0.55, 2.03, -0.46), AMBER, 58000., 1.93),
                lamp(v(1.49, 2.16, 0.09), OPAL, 79000., 2.51),
                lamp(v(2.64, 1.28, -0.42), AMBER, 34500., 1.57),
            ];
            LIGHTS
        }
        Room::Workshop => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(0., 2.17, 0.12), AMBER, 205000., 3.18),
                lamp(v(-2.79, 1.67, 0.06), OPAL, 55000., 1.95),
                lamp(
                    v(3.16, 0.75, 0.76),
                    Color::srgb(1., 0.42, 0.12),
                    56000.,
                    1.84,
                ),
            ];
            LIGHTS
        }
        Room::Laboratory => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(-1.757, 2.11, 0.17), OPAL, 128000., 2.82),
                lamp(v(0., 2.11, 0.17), OPAL, 107000., 2.51),
                lamp(v(1.757, 2.11, 0.17), OPAL, 128000., 2.82),
            ];
            LIGHTS
        }
        Room::Containment => {
            const LIGHTS: &[Lamp] = &[
                lamp(v(-1.26, 1.11, 0.42), AQUA, 146000., 2.73),
                lamp(v(1.26, 1.11, 0.42), AQUA, 146000., 2.73),
                lamp(v(3.05, 2.08, 0.18), OPAL, 41500., 1.92),
            ];
            LIGHTS
        }
    }
}
