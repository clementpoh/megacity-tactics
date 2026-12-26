//! The left arm takes the weight. The right hand stays clear of the ground.
use super::*;

const FIST: Leg = Leg {
    socket: Vec3::new(-0.28, 0.54, 0.07),
    knee: Vec3::new(-0.385, 0.185, 0.11),
    ankle: Vec3::new(-0.356, -0.209, 0.30),
};
const HAND: Leg = Leg {
    socket: Vec3::new(0.29, 0.574, 0.056),
    knee: Vec3::new(0.422, 0.292, -0.017),
    ankle: Vec3::new(0.263, 0.142, 0.18),
};

fn hind(side: f32) -> Leg {
    Leg {
        socket: Vec3::new(side * 0.132, 0.084, -0.09),
        knee: Vec3::new(side * 0.201, -0.129, 0.036),
        ankle: Vec3::new(side * 0.215, -0.32, -0.16),
    }
}

impl Rig {
    pub(super) fn vatborn(
        &self,
        walk: &WalkMotion,
        playback: &CombatPlayback,
        id: UnitId,
        time: f32,
        fall: f32,
        mut set: impl FnMut(Entity, Transform),
    ) {
        let (progress, distance) = walk.step_progress();
        let cycles = distance.ceil().max(1.);
        let phase = progress * cycles;
        let stride = distance / cycles;
        let alive = 1. - fall;
        let moving = smooth(progress.min(1. - progress) * 10.) * alive;
        let sway = (phase * TAU).sin() * moving;
        let cycle = time * 2.7 + f32::from(id.0);
        let breath = cycle.sin() * alive;
        // Let the unweighted arm trail a shoulder as the chest settles.
        let lag = (cycle - 0.83).sin() * (alive - moving);
        let turn = self.turn.lean * alive;
        // Lift, drive through the contact marker, then let the fist settle
        // before the shoulder comes back up.
        let t = playback.melee_phase(id).unwrap_or(0.);
        let drive = smooth((t - 0.26) / 0.2);
        let raised = smooth(self.windup) * alive;
        let wind = smooth(t / 0.26).max(raised) * (1. - drive);
        let hit = drive * (1. - smooth((t - 0.51) / 0.49));
        let recoil = playback.impact(id).map_or(0., |(t, _)| {
            smooth(t / 0.16) * (1. - smooth((t - 0.16) / 0.84))
        });
        let fold = smooth((fall - 0.15) / 0.85);
        // Rotate about the hips as the knees buckle.
        let hips = Vec3::new(0., 0.08, -0.09);
        let rotation = Quat::from_euler(
            EulerRot::ZXY,
            0.037 + 0.1 * sway + 0.15 * hit - 0.16 * wind - 0.17 * recoil - 0.06 * turn
                + 0.28 * fold,
            0.05 * sway.abs() - 0.13 * wind + 0.19 * hit - 0.155 * recoil + 0.98 * fold,
            -0.09 * sway - 0.37 * wind + 0.38 * hit + 0.1 * recoil,
        );
        let shift = Vec3::new(
            -0.062 * sway - 0.028 * hit - 0.08 * fold,
            0.013 * breath
                - 0.063 * moving
                - 0.05 * sway.abs()
                - 0.058 * wind
                - 0.044 * hit
                - 0.255 * fall,
            0.055 * hit - 0.047 * wind - 0.032 * recoil - 0.18 * fold,
        );
        let torso =
            Transform::from_rotation(rotation).with_translation(hips - rotation * hips + shift);
        set(self.torso, torso);
        let neck = Vec3::new(0., 0.66, 0.182);
        let nod = Quat::from_euler(
            EulerRot::YXZ,
            0.24 * turn + 0.07 * (time * 1.6).sin() * alive - 0.19 * hit,
            -0.036 * breath + 0.14 * hit - 0.2 * recoil - 0.35 * fold,
            -0.06 * sway,
        );
        set(
            self.head,
            Transform::from_rotation(nod).with_translation(neck - nod * neck),
        );
        let mut limb = |index: usize, leg: &Leg, step| {
            for (&joint, pose) in self.limbs[index].iter().zip(leg.solve(torso, step)) {
                set(joint, pose);
            }
        };
        // Scrape forward on the knuckles instead of lifting like a foot.
        let mut drag = footstep(phase, stride, 0.018);
        drag.z *= 0.66;
        drag.y += (0.32 + 0.21 * raised) * wind
            + 0.42 * hit
            + 0.036 * recoil
            + 0.4 * self.turn.lift(1.) * alive;
        drag.z += 0.51 * hit - 0.115 * wind + 0.06 * fold;
        drag.x += 0.26 * hit - 0.07 * wind - 0.035 * fold;
        limb(0, &FIST, drag);
        let free = Vec3::new(
            0.045 * sway.abs() + 0.083 * hit,
            0.065 * sway + 0.048 * lag + 0.11 * wind + 0.066 * recoil - 0.412 * fall,
            0.125 * sway + 0.038 * lag - 0.083 * hit + 0.048 * wind + 0.229 * fold,
        );
        limb(1, &HAND, free);
        for (index, side) in [(2, -1.), (3, 1.)] {
            let mut step = footstep(phase + if index == 2 { 0.5 } else { 0. }, stride, 0.106);
            step.y += self.turn.lift(side) * alive;
            step.z -= 0.23 * fall;
            step.x += 0.06 * side * fall;
            limb(index, &hind(side), step);
        }
    }
}
