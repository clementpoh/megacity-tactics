//! A Husk gets up again as a shell when it is killed (ADR 0060). Nothing hurts a shell, and
//! only fire or live water stops it. It walks at half pace and never steers round either one.
use super::*;
use crate::fog::Facing;
use crate::grid::{Embedded, MapPart, Material, TileGridBuilder};

pub const HUSK_HP: u16 = 8;
/// A shell pays this many times the ordinary AP for a step.
pub const SHELL_FACTOR: u16 = 2;
pub const HUSK_SEED: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuskState {
    Living,
    /// Dead, with no hit points left to take, and still walking.
    Shell,
}

impl Unit {
    pub fn is_shell(&self) -> bool {
        self.kind == UnitKind::Husk(HuskState::Shell)
    }

    /// Whether fire or live water is on this shell now.
    pub(super) fn shell_breaks(&self, grid: &TileGrid) -> bool {
        self.is_shell()
            && (self.conditions.iter().any(|c| c.status == Status::Burning)
                || matches!(
                    self.floor_status(grid),
                    Some(Status::Burning | Status::KnockedDown)
                ))
    }
}

impl Battle {
    /// Put a creature in the place of one of the patrol. It keeps that person's id,
    /// initiative and starting place.
    pub(super) fn recast(&mut self, kind: UnitKind, hp: u16) -> Option<UnitId> {
        let (unit, _) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.side == Side::Enemy && u.kind == UnitKind::Standard)?;
        unit.kind = kind;
        unit.hp = hp;
        unit.full_hp = hp;
        Some(unit.id)
    }

    pub(crate) fn field_husk(&mut self) {
        self.recast(UnitKind::Husk(HuskState::Living), HUSK_HP);
    }

    /// Whether a unit that was just killed is still walking. A living Husk becomes a shell
    /// here, unless it is on fire.
    pub(super) fn walks_on(&mut self, id: UnitId, effects: &mut ActionEffects) -> bool {
        let Some((u, ap)) = self.units.iter_mut().find(|(u, _)| u.id == id) else {
            return false;
        };
        match u.kind {
            UnitKind::Husk(HuskState::Shell) => return true,
            UnitKind::Husk(HuskState::Living)
                if !u.conditions.iter().any(|c| c.status == Status::Burning) => {}
            _ => return false,
        }
        *ap = Ap::empty();
        u.hp = 0;
        u.kind = UnitKind::Husk(HuskState::Shell);
        u.conditions.clear();
        // One that was knocked out first gets up as well.
        u.down = None;
        self.encounters.defeat(UnitKind::Husk(HuskState::Living));
        effects.events.push(Event::WalksOn { unit: id });
        true
    }

    /// Two agents with a gas pipe, a conduit and a water tank to hand, and two Husks that
    /// have heard them. Killing the first leaves its shell in play.
    fn husk_field() -> Self {
        let at = |x, y| GridPos { x, y, z: 0 };
        let agent = |id, y, initiative| {
            Unit::with_facing(
                UnitId(id),
                Side::Squad,
                at(2, y),
                10,
                initiative,
                Facing::East,
            )
            .with_weapon(crate::ranged::CARBINE)
        };
        let husk = |id, y, initiative| {
            Unit::with_facing(
                UnitId(id),
                Side::Enemy,
                at(10, y),
                HUSK_HP,
                initiative,
                Facing::West,
            )
            .with_kind(UnitKind::Husk(HuskState::Living))
        };
        let mut battle = Self::new(vec![
            agent(1, 5, 10),
            agent(2, 9, 9),
            husk(10, 4, 5),
            husk(11, 10, 4),
        ]);
        battle.deploy(crate::soldiers::Lineup::study());
        battle.pressure = Some(crate::pressure::Conditions::default());
        battle.hear(&[Act {
            at: at(3, 7),
            noise: Noise::Gunfire,
            seen: Vec::new(),
        }]);
        battle
    }
}

/// Standalone deterministic scenario. The two agents never join a campaign.
pub fn husk_study() -> crate::replay::SimState {
    let mut room = TileGridBuilder::new(15, 15, 1);
    for y in 0..15 {
        for x in 0..15 {
            let system = match (x, y) {
                (7, 5) => Some(EmbeddedSystem::WaterTank),
                (7, 4) => Some(EmbeddedSystem::PowerConduit),
                (7, 10) => Some(EmbeddedSystem::GasTank),
                _ => None,
            };
            let kind = match (x, y) {
                (0 | 14, _) | (_, 0 | 14) => PartKind::Wall,
                _ if system.is_some() => PartKind::Prop,
                (4, 4 | 10) | (9, 6 | 8) => PartKind::Prop,
                _ => PartKind::Floor,
            };
            room.place(
                GridPos { x, y, z: 0 },
                MapPart {
                    kind,
                    material: if kind == PartKind::Prop {
                        Material::Metal
                    } else {
                        Material::Concrete
                    },
                    hp: match kind {
                        PartKind::Wall => 20,
                        _ if system.is_some() => 4,
                        _ => 8,
                    },
                    embedded: system.map(|system| Embedded {
                        system,
                        owner: None,
                        value: 0,
                    }),
                    owner: None,
                    value: 0,
                },
            );
        }
    }
    crate::replay::SimState::mission(room.build(), HUSK_SEED, Battle::husk_field(), 0)
}

#[cfg(test)]
#[path = "husk_tests.rs"]
mod tests;
