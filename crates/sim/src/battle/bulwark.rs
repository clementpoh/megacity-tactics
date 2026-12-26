//! The Amarant war-graft and its standalone field study.
use super::*;
use crate::fog::Facing;
use crate::grid::{Embedded, MapPart, Material, TileGridBuilder};
use crate::projects::Project;

pub const BULWARK_SEED: u64 = 2;
pub const BULWARK_HP: u16 = 8;
pub const BULWARK_VALUE: u32 = 50;

impl Unit {
    /// Direct impact only. Environmental damage bypasses directional plating.
    pub(crate) fn impact_damage(&self, from: GridPos, amount: u16) -> u16 {
        if self.plated_from(from) || self.is_shell() {
            0
        } else {
            self.birds_lost(self.through_hide(amount))
        }
    }

    /// A chosen shot. An Aimed one finds the gap between the plates once the Bureau has
    /// studied them (research U12).
    pub(crate) fn shot_damage(&self, shooter: &Unit, mode: ShotMode, amount: u16) -> u16 {
        if self.leads_flock(shooter, mode) {
            return self.hp;
        }
        // The spread of a shotgun takes more than one bird.
        let in_full = if self.flies() {
            shooter.weapon.is_some_and(|w| w.scatter)
        } else {
            mode == ShotMode::Aimed && shooter.briefing.has(Project::PlateGraft)
        };
        if in_full {
            amount
        } else {
            self.impact_damage(shooter.pos, amount)
        }
    }

    /// Measure the front arc from the centre of the entire body. Double
    /// coordinates so a half-cell centre stays exact, even on diagonals.
    pub fn plated_from(&self, source: GridPos) -> bool {
        if self.kind != UnitKind::Bulwark {
            return false;
        }
        let Some((fx, fy)) = self.facing.step() else {
            return false;
        };
        let dx = 2 * (i32::from(source.x) - i32::from(self.pos.x)) - 1;
        let dy = 2 * (i32::from(source.y) - i32::from(self.pos.y)) - 1;
        dx * fx + dy * fy >= 0
    }
}

pub(super) fn graft_room() -> TileGrid {
    let at = |x, y| GridPos { x, y, z: 0 };
    let mut room = TileGridBuilder::new(14, 11, 1);
    for y in 0..11 {
        for x in 0..14 {
            let system = match (x, y) {
                (7, 3) => Some(EmbeddedSystem::WaterTank),
                (5, 3) => Some(EmbeddedSystem::PowerConduit),
                _ => None,
            };
            let kind = match (x, y) {
                (0 | 13, _) | (_, 0 | 10) | (3..=4 | 9..=10, 2 | 8) => PartKind::Wall,
                (2 | 11, 4 | 6) => PartKind::Prop,
                _ if system.is_some() => PartKind::Prop,
                _ => PartKind::Floor,
            };
            room.place(
                at(x, y),
                MapPart {
                    kind,
                    material: if system.is_some() || y == 5 || y == 6 {
                        Material::Metal
                    } else {
                        Material::Concrete
                    },
                    hp: if system.is_some() { 4 } else { 12 },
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
    room.build()
}

pub fn bulwark_study() -> crate::replay::SimState {
    let at = |x, y| GridPos { x, y, z: 0 };
    let mut battle = Battle::new(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(4, 5), 10, 10, Facing::East)
            .with_weapon(crate::ranged::CARBINE),
        Unit::with_facing(UnitId(2), Side::Squad, at(10, 5), 10, 9, Facing::NorthWest)
            .with_weapon(crate::ranged::CARBINE),
        Unit::with_facing(
            UnitId(10),
            Side::Enemy,
            at(7, 5),
            BULWARK_HP,
            5,
            Facing::West,
        )
        .with_kind(UnitKind::Bulwark),
    ]);
    battle.deploy(crate::soldiers::Lineup::study());
    crate::replay::SimState::mission(graft_room(), BULWARK_SEED, battle, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ranged::{Stray, strays};
    #[test]
    fn a_stray_reaching_a_bulwark_checks_its_own_front_plate() {
        let study = bulwark_study();
        let mut grid = study.grid().clone();
        let at = |x, y| GridPos { x, y, z: 0 };
        for (id, x, damage) in [(UnitId(1), 7, 0), (UnitId(2), 8, 4)] {
            let b = study.battle().unwrap();
            let actor = b.unit(id).unwrap();
            let graft = UnitId(10);
            let target = UnitId(11);
            let aim = at(x, 4);
            let mut battle = Battle::new(vec![
                actor.clone(),
                b.unit(graft).unwrap().clone(),
                Unit::new(target, Side::Enemy, aim, 8, 1),
            ]);
            let stray = strays(&grid, &battle, actor.pos(), aim, |_| true)
                .into_iter()
                .find(|s| matches!(s,Stray::Combatant(_,unit) if *unit==graft))
                .unwrap();
            let effects = battle
                .apply_recording_effects(
                    &mut grid,
                    Command::Shoot { unit: id, target },
                    AttackRoll::Stray(stray),
                    |_, _, _, _, _| AttackRoll::Hit,
                )
                .unwrap();
            assert!(effects.events.iter().any(|event| matches!(event,Event::StrayUnit{target,damage:d,..} if *target==graft && *d==damage)));
            assert_eq!(battle.unit(graft).unwrap().hp(), BULWARK_HP - damage);
        }
    }
}
