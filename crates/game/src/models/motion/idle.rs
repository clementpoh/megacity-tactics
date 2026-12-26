//! Secondary motion for calm civilians. Only public appearance and a
//! shopper's ordinary routine affect the pose, including before a reveal.
use bevy::prelude::*;
use sim::civilians::{Civilian, CivilianId};
use sim::grid::{GridPos, TileGrid};

use super::stance::{Pivot, around, pivot};
use crate::{Shade, Shape, part_look};

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Idle {
    pub(crate) yaw: Option<f32>,
    glance: f32,
    settle: f32,
    inspect: f32,
    gesture: f32,
    bend: f32,
    duck: f32,
    crouch: f32,
}

pub(crate) struct Flinch {
    elapsed: f32,
    strength: f32,
}

impl super::CivilianMotion {
    pub(crate) fn startle(&mut self, id: CivilianId, distance: f32, broken: bool) {
        let strength = (1. - 0.15 * distance) * if broken { 1. } else { 0.54 };
        if self
            .flinch
            .as_ref()
            .is_some_and(|f| f.elapsed < 0.18 && f.strength >= strength)
        {
            return;
        }
        self.flinch = Some(Flinch {
            elapsed: -0.026 * distance - 0.013 * f32::from(id.0 % 4),
            strength,
        });
    }

    /// Stay ducked behind cover for as long as the crowd says so.
    pub(crate) fn hide(&mut self, hiding: bool, dt: f32) {
        self.hidden += (f32::from(hiding) - self.hidden) * (1. - (-9. * dt).exp());
        self.idle.duck = self.idle.duck.max(self.hidden);
        self.idle.crouch = self.hidden;
    }

    pub(crate) fn react(&mut self, dt: f32, standing: bool) {
        let Some(f) = &mut self.flinch else { return };
        f.elapsed += dt;
        if !standing || f.elapsed >= 0.94 {
            self.flinch = None;
            return;
        }
        let ease = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let duck = f.strength * ease(f.elapsed / 0.14) * ease((0.94 - f.elapsed) / 0.65);
        self.idle.duck = duck;
        self.idle.glance *= 1. - duck;
        self.idle.inspect *= 1. - duck;
        self.idle.gesture *= 1. - duck;
        self.idle.bend *= 1. - duck;
    }
}

#[derive(Component)]
pub(crate) struct Bystander {
    pivots: [Entity; 4],
    free_arm: Option<Entity>,
    hips: Entity,
    legs: [(Entity, Entity); 2],
}

// A full crouch keeps both boots planted. With these angles the thigh and shin, 0.21 and
// 0.15 long, bring the hips down by `SINK` and leave them above the boots.
const SINK: f32 = 0.135;
const THIGH: f32 = 0.70;
const SHIN: f32 = 1.13;

impl Bystander {
    pub(crate) fn bind(
        commands: &mut Commands,
        actor: Entity,
        root: Entity,
        bones: &Children,
        names: &Query<&Name>,
        free_hand: bool,
    ) {
        let hips = pivot(commands, root, "civilian hips");
        let legs = ["civilian leg_L", "civilian leg_R"].map(|name| {
            let hip = pivot(commands, hips, name);
            (hip, pivot(commands, hip, "civilian knee"))
        });
        let body = pivot(commands, hips, "civilian lean");
        let neck = pivot(commands, body, "civilian gaze");
        let arm = pivot(commands, body, "civilian gesture");
        let elbow = pivot(commands, arm, "civilian elbow");
        let free_arm = free_hand.then(|| pivot(commands, body, "relaxed forearm"));
        for &bone in bones {
            let Ok(name) = names.get(bone) else { continue };
            let parent = match name.as_str() {
                "pelvis" => hips,
                "thigh_L" => legs[0].0,
                "shin_L" | "knee_fold_L" => legs[0].1,
                "thigh_R" => legs[1].0,
                "shin_R" | "knee_fold_R" => legs[1].1,
                "head" => neck,
                "spine" | "chest" | "upper_arm_L" | "elbow_fold_L" => body,
                "forearm_L" => free_arm.unwrap_or(body),
                "upper_arm_R" | "elbow_fold_R" => arm,
                "forearm_R" => elbow,
                _ => continue,
            };
            commands.entity(bone).insert(ChildOf(parent));
        }
        commands.entity(actor).insert(Self {
            pivots: [body, neck, arm, elbow],
            free_arm,
            hips,
            legs,
        });
    }

    pub(crate) fn idle(c: &Civilian, grid: &TileGrid, t: f32) -> Idle {
        let id = f32::from(c.id().0);
        let cycle = (t / (8.2 + id % 4. * 0.61) + id * 0.382).fract();
        // Smoothly look down first, then lift a hand. Pause between glances.
        let pulse =
            |center: f32, width: f32| (1. - ((cycle - center) / width).powi(2)).max(0.).powi(2);
        let yaw = c.home().and_then(|_| stall_yaw(grid, c.pos()));
        let mut idle = Idle {
            yaw,
            // A commuter leans onto one side, looks, then settles back.
            // Feet stay on the lower-body rig. A flinch cancels the lean.
            settle: 0.098 * pulse(0.29, 0.24) - 0.075 * pulse(0.78, 0.21),
            glance: 0.48 * pulse(0.75, 0.16) - 0.31 * pulse(0.16, 0.15),
            gesture: 0.19 * pulse(0.64, 0.2),
            ..default()
        };
        if yaw.is_some() {
            idle.inspect = pulse(0.34, 0.27);
            idle.gesture = 0.63 * pulse(0.4, 0.16);
            idle.bend = 0.54 * pulse(0.36, 0.17);
        } else if let sim::civilians::Affiliation::Faction(id) = c.affiliation()
            && let Some((trade, ..)) = crate::models::people::workwear(id)
        {
            use crate::models::people::Trade;
            let beat = pulse(0.55, 0.2);
            match trade {
                // Look down and reach out to check the work.
                Trade::Service => {
                    idle.inspect = beat;
                    idle.gesture += 0.83 * beat;
                    idle.bend = 0.32 * pulse(0.61, 0.14);
                }
                // Acknowledgement followed by a small nod.
                Trade::Office => {
                    idle.gesture += 0.30 * beat;
                    idle.bend = 0.77 * beat;
                    idle.inspect = 0.56 * pulse(0.66, 0.09);
                }
                // Pause and listen, then look across the crowd.
                Trade::Field => {
                    idle.glance += 0.44 * pulse(0.62, 0.14);
                    idle.gesture += 0.57 * beat;
                    idle.bend = 1.58 * beat;
                }
            }
        }
        idle
    }

    pub(super) fn pose(
        &self,
        transforms: &mut Query<&mut Transform, With<Pivot>>,
        idle: &Idle,
        weight: f32,
    ) {
        if let Some(e) = self.free_arm
            && let Ok(mut arm) = transforms.get_mut(e)
        {
            // Lower the hand from the missing bag strap during idle only.
            let rest = Quat::from_rotation_z(-2.1) * Quat::from_rotation_y(-1.23);
            *arm = around(
                Vec3::new(0.0423, 0.0712, 0.1224),
                Quat::IDENTITY.slerp(rest, weight * (1. - idle.duck)),
            );
        }
        if let Ok(mut hips) = transforms.get_mut(self.hips) {
            *hips = Transform::from_xyz(0., -SINK * idle.crouch, 0.);
        }
        for (hip, knee) in self.legs {
            if let Ok([mut hip, mut knee]) = transforms.get_many_mut([hip, knee]) {
                *hip = around(
                    Vec3::new(-0.008, 0.01, 0.),
                    Quat::from_rotation_z(THIGH * idle.crouch),
                );
                *knee = around(
                    Vec3::new(0.012, -0.2, 0.),
                    Quat::from_rotation_z(-(THIGH + SHIN) * idle.crouch),
                );
            }
        }
        let Ok([mut body, mut neck, mut arm, mut elbow]) = transforms.get_many_mut(self.pivots)
        else {
            return;
        };
        let settle = idle.settle * weight * (1. - idle.duck);
        *body = around(
            Vec3::Y * 0.071,
            Quat::from_rotation_x(settle)
                * Quat::from_rotation_y(0.31 * idle.glance)
                * Quat::from_rotation_z(
                    -0.18 * idle.inspect - 0.72 * idle.duck + 0.34 * idle.crouch,
                ),
        );
        *neck = around(
            Vec3::new(-0.012, 0.254, 0.),
            Quat::from_rotation_x(-0.65 * settle)
                * Quat::from_rotation_y(idle.glance)
                * Quat::from_rotation_z(-0.17 * idle.inspect - 0.34 * idle.duck),
        );
        *arm = around(
            Vec3::new(-0.011, 0.222, -0.093),
            Quat::from_rotation_z(idle.gesture + 1.26 * idle.duck),
        );
        // The free arm bends first, then extends as the shopper gestures.
        *elbow = around(
            Vec3::new(-0.022, 0.063, -0.126),
            Quat::from_rotation_z(idle.bend + 2.05 * idle.duck),
        );
    }
}

// Use the same classification as the drawn market. A demolished stall,
// steam or a wall between the shopper and the counter ends the interaction.
fn stall_yaw(grid: &TileGrid, from: GridPos) -> Option<f32> {
    let mut nearest = None;
    // Include counters two cells away and one cell to the side.
    const MAX_DISTANCE_SQUARED: i16 = 5;
    let mut best = MAX_DISTANCE_SQUARED + 1;
    for dx in -2_i16..=2 {
        for dy in -2_i16..=2 {
            let distance = dx * dx + dy * dy;
            if distance == 0 || distance >= best {
                continue;
            }
            let (Some(x), Some(y)) = (from.x.checked_add_signed(dx), from.y.checked_add_signed(dy))
            else {
                continue;
            };
            let pos = GridPos { x, y, z: from.z };
            if grid
                .get(pos)
                .is_some_and(|part| part_look(part) == (Shape::Low, Shade::Wood))
                && sim::fog::sees(grid, from, pos)
            {
                best = distance;
                nearest = Some(f32::from(dx).atan2(f32::from(dy)));
            }
        }
    }
    nearest
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        civilians::Affiliation,
        sites::{CAISSON, PAX, RESERVE},
    };

    #[test]
    fn the_idle_gives_no_warning_of_a_window() {
        let grid = sim::prototype_map::prototype_map();
        let commuter = Civilian::new(
            CivilianId(5),
            GridPos { x: 11, y: 13, z: 0 },
            Affiliation::Public,
        );
        let concealed = commuter.with_nature(sim::civilians::Nature::Window);
        for i in 0..100 {
            let a = Bystander::idle(&commuter, &grid, i as f32 / 10.);
            let b = Bystander::idle(&concealed, &grid, i as f32 / 10.);
            assert_eq!(a, b);
        }
    }

    #[test]
    fn the_same_public_id_gestures_differently_at_work() {
        let grid = sim::prototype_map::prototype_map();
        let pose = |job| {
            let person = Civilian::new(CivilianId(1), GridPos { x: 11, y: 12, z: 0 }, job);
            Bystander::idle(&person, &grid, (0.55 - 0.382) * (8.2 + 0.61))
        };
        let [service, office, field] =
            [CAISSON, RESERVE, PAX].map(|id| pose(Affiliation::Faction(id)));
        assert!(service.inspect > 0.9 && service.gesture > office.gesture);
        assert!(field.bend > office.bend && office.bend > service.bend);
        assert_eq!(pose(Affiliation::Public).bend, 0.);
    }
}
