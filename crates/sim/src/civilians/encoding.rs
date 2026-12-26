//! Fixed replay encoding. Preserve field order for existing journals.
use super::{Affiliation, Awareness, Civilian, Crowd, Movement, Nature, Role};
use crate::replay::Fnv1a;

impl Crowd {
    pub(crate) fn encode(&self, h: &mut Fnv1a, legacy: bool) {
        if !legacy && !self.legacy_injuries {
            h.write_u64(0x4349564850);
            h.write_u64(self.dead.len() as u64);
            for person in &self.dead {
                write_civilian(h, person, legacy);
            }
        }
        if self.persistent_exits {
            h.write_u64(0x45584954);
        }
        if self.hides {
            h.write_u64(0x48494445);
        }
        if self.unrest {
            h.write_u64(0x554e52455354);
        }
        if self.queues {
            h.write_u64(0x5155455545);
        }
        if !self.deliberate.is_empty() {
            h.write_u64(0x53484f5645);
            h.write_u64(self.deliberate.len() as u64);
            for id in &self.deliberate {
                h.write_u64(u64::from(id.0));
            }
        }
        if self.injured_before_turning > 0 {
            h.write_u64(HURT_TAG);
            h.write_u64(self.injured_before_turning as u64);
        }
        if let Some(unit) = self.led_by {
            h.write_u64(0x4c454144);
            h.write_u64(u64::from(unit.0));
        }
        h.write_u64(self.present().len() as u64);
        for c in self.present() {
            write_civilian(h, c, legacy);
        }
        if !self.taken.is_empty() {
            h.write_u64(0x54414b454e);
            h.write_u64(self.taken.len() as u64);
            for c in &self.taken {
                write_civilian(h, c, legacy);
            }
        }
        h.write_u64(self.evacuated().len() as u64);
        for c in self.evacuated() {
            write_civilian(h, c, legacy);
        }
    }
}
/// Hash one civilian. Civilians on the map are already in id order, and the evacuated
/// list keeps the order they left in, which is itself part of the state.
fn write_civilian(h: &mut Fnv1a, c: &Civilian, legacy: bool) {
    h.write_u64(u64::from(c.id().0));
    h.write_u64(u64::from(c.pos().x));
    h.write_u64(u64::from(c.pos().y));
    h.write_u64(u64::from(c.pos().z));
    if let Some(unit) = c.carrier() {
        h.write_u64(0x4341525259);
        h.write_u64(u64::from(unit.0));
    }
    if c.reassured {
        h.write_u64(0x43414C4D);
    }
    if let Some(p) = c.destination {
        h.write_u64(0x474f414c);
        h.write_u64(u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32);
    }
    match c.affiliation() {
        Affiliation::Public => h.write_u64(0),
        Affiliation::Faction(f) => {
            h.write_u64(1);
            h.write_u64(u64::from(f.0));
        }
    }
    h.write_u64(match c.awareness() {
        Awareness::Unaware => 0,
        Awareness::Witness => 1,
    });
    h.write_u64(match c.movement() {
        Movement::Staying => 0,
        Movement::Evacuating => 1,
        Movement::Fleeing => 2,
        Movement::Sheltering => 3,
    });
    // A shopper's routine home (ADR 0014). Passers-by write nothing, so a battle with no
    // shoppers hashes as it did before routines existed.
    if let Some(home) = c.home() {
        h.write_u64(2);
        h.write_u64(u64::from(home.x));
        h.write_u64(u64::from(home.y));
        h.write_u64(u64::from(home.z));
    }
    // Only a hidden Window writes its nature, so crowds without one hash as before.
    if c.nature() == Nature::Window {
        h.write_u64(WINDOW_TAG);
    }
    if c.armed {
        h.write_u64(ARMED_TAG);
    }
    if c.gagged {
        h.write_u64(GAG_TAG);
    }
    if c.dazed {
        h.write_u64(DAZE_TAG);
    }
    // Only the press writes its role, so crowds without press hash as before.
    if c.role() == Role::Press {
        h.write_u64(PRESS_TAG);
    }
    // Harm (ADR 0026): only a hurt civilian writes it.
    if c.is_hurt() {
        h.write_u64(HURT_TAG);
    }
    use super::Health;
    use crate::soldiers::Down;
    if !legacy && c.health != Health::LegacyHurt && (c.is_hurt() || c.burning() != 0) {
        h.write_u64(0x43415345);
        let (state, remaining) = match c.health {
            Health::Active(hp) => (1, hp),
            Health::Down(Down::Bleeding(n)) => (2, u16::from(n)),
            Health::Down(Down::Unconscious(n)) => (3, u16::from(n)),
            Health::Down(Down::Restrained) => (5, 0),
            Health::Dead | Health::LegacyHurt => (4, 0),
        };
        h.write_u64(state);
        h.write_u64(u64::from(remaining));
        h.write_u64(u64::from(c.burning()));
    }
    // Fear (ADR 0025): only a frightened civilian writes it, so calm crowds hash as before.
    if let Some(f) = c.fear() {
        h.write_u64(FEAR_TAG);
        h.write_u64(u64::from(f.x));
        h.write_u64(u64::from(f.y));
        h.write_u64(u64::from(f.z));
        h.write_u64(u64::from(c.is_spreading_panic()));
    }
}

/// Marks a civilian with a pistol (ADR 0021).
const ARMED_TAG: u64 = 0xA43D;
/// Marks a witness under a gag order (ADR 0058).
const GAG_TAG: u64 = 0x4741_4745_4400;
/// Marks a civilian on the floor after a crowd stunner (ADR 0057).
const DAZE_TAG: u64 = 0x4441_5A45;
/// Marks a press civilian in the hash encoding.
const PRESS_TAG: u64 = 0x9E55;
/// Marks a civilian hurt in a blast (ADR 0026).
const HURT_TAG: u64 = 0x4A27;
/// Marks a frightened civilian in the crowd encoding (ADR 0025).
const FEAR_TAG: u64 = 0xFEA2;
/// Marks a hidden Window in the crowd encoding (ADR 0021).
const WINDOW_TAG: u64 = 0x3171;
