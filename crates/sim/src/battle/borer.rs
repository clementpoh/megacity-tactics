//! A Borer goes through walls and floors instead of around them (ADR 0059). Its hide turns
//! part of every hit while it is on its feet, fire does nothing to it, and live water or a
//! fall leaves it on its back.
use super::*;
use crate::fog::Facing;
use crate::grid::{Embedded, MapPart, Material, TileGridBuilder};

pub const BORER_HP: u16 = 12;
/// Damage one bite does to a wall, a prop or the raised floor it stands on. Two bites take
/// a concrete wall, so a wall always costs it a turn.
pub const DIG_DAMAGE: u16 = 10;
/// What the hide takes off each hit while the Borer is on its feet. A hit that lands always
/// does at least 1.
pub const HIDE: u16 = 2;
pub const BORER_SEED: u64 = 3;

impl Unit {
    /// What is left of `amount` after the hide.
    pub(super) fn through_hide(&self, amount: u16) -> u16 {
        if self.hide_holds() {
            amount.saturating_sub(HIDE).max(amount.min(1))
        } else {
            amount
        }
    }

    /// The hide only helps a Borer that is on its feet.
    pub fn hide_holds(&self) -> bool {
        self.kind == UnitKind::Borer
            && self.down.is_none()
            && !self
                .conditions
                .iter()
                .any(|c| matches!(c.status, Status::KnockedDown | Status::Prone))
    }

    /// Whether this unit can bite through the raised floor under it.
    pub(super) fn digs_down(&self, grid: &TileGrid, at: GridPos) -> bool {
        self.kind == UnitKind::Borer && self.pos == at && grid.breaks_through(at)
    }
}

impl Battle {
    /// Keep the section's patrol, initiative and starting place, as a Stoker does.
    pub(crate) fn field_borer(&mut self) {
        if let Some((unit, _)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.side == Side::Enemy && u.kind == UnitKind::Standard)
        {
            unit.kind = UnitKind::Borer;
            unit.hp = BORER_HP;
            unit.full_hp = BORER_HP;
        }
    }

    /// Two agents behind concrete, and a Borer that has heard them. The wall between them
    /// holds a power conduit beside a water tank.
    fn field_study() -> Self {
        let at = |x, y| GridPos { x, y, z: 0 };
        let mut battle = Self::new(vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(3, 4), 10, 10, Facing::East)
                .with_weapon(crate::ranged::CARBINE),
            Unit::with_facing(UnitId(2), Side::Squad, at(3, 6), 10, 9, Facing::East)
                .with_weapon(crate::ranged::CARBINE),
            Unit::with_facing(
                UnitId(10),
                Side::Enemy,
                at(11, 5),
                BORER_HP,
                5,
                Facing::West,
            )
            .with_kind(UnitKind::Borer),
        ]);
        battle.deploy(crate::soldiers::Lineup::study());
        battle.pressure = Some(crate::pressure::Conditions::default());
        battle.hear(&[Act {
            at: at(3, 5),
            noise: Noise::Gunfire,
            seen: Vec::new(),
        }]);
        battle
    }
}

/// Standalone deterministic scenario. The two agents never join a campaign.
pub fn borer_study() -> crate::replay::SimState {
    let mut room = TileGridBuilder::new(14, 15, 1);
    for y in 0..15 {
        for x in 0..14 {
            let system = match (x, y) {
                (6, 3) => Some(EmbeddedSystem::WaterTank),
                (7, 4) => Some(EmbeddedSystem::PowerConduit),
                _ => None,
            };
            let kind = match (x, y) {
                (0 | 13, _) | (_, 0 | 14) => PartKind::Wall,
                // The only door is the long way round.
                (7, 13) => PartKind::Floor,
                (7, _) => PartKind::Wall,
                (6, 3) | (4, 2 | 8) | (10, 3 | 7) => PartKind::Prop,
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
    crate::replay::SimState::mission(room.build(), BORER_SEED, Battle::field_study(), 0)
}

#[cfg(test)]
#[path = "borer_tests.rs"]
mod tests;
