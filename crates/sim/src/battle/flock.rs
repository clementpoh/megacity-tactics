//! A Murmuration is a flock of birds that moves as one unit (ADR 0061). It flies over walls and
//! between floors, every hit takes one bird, and it never comes near a fire.
use super::*;
use crate::fog::Facing;
use crate::grid::{Embedded, MapPart, Material, TileGridBuilder};
use crate::ranged::distance;

/// Birds in a flock. Each one is a hit point.
pub const FLOCK_BIRDS: u16 = 5;
pub const SWOOP_AP: u8 = 2;
/// How far one flight goes, in tiles. Each level up or down counts as `SWOOP_LEVEL` of them.
pub const SWOOP_RANGE: u16 = 6;
pub const SWOOP_LEVEL: u16 = 2;
/// The birds land nowhere within this many tiles of a fire.
pub const FIRE_FEAR: u16 = 2;
pub const MURMURATION_SEED: u64 = 3;

impl Unit {
    /// Off the ground: nothing on the floor touches it, and nothing shoves it or knocks it over.
    pub fn flies(&self) -> bool {
        self.kind == UnitKind::Murmuration && self.down.is_none()
    }

    /// A hit takes one bird, however hard it was.
    pub(super) fn birds_lost(&self, amount: u16) -> u16 {
        if self.flies() { amount.min(1) } else { amount }
    }

    /// Half the birds that are left, rounded up, get through to whoever they are at.
    pub(super) fn pecks(&self) -> Option<u16> {
        (self.kind == UnitKind::Murmuration).then(|| self.hp.div_ceil(2))
    }

    /// Whether this shot picks out the bird that steers the flock, and scatters the rest
    /// (research U11).
    pub fn leads_flock(&self, shooter: &Unit, mode: crate::ranged::ShotMode) -> bool {
        self.flies()
            && mode == crate::ranged::ShotMode::Aimed
            && shooter
                .briefing
                .has(crate::projects::Project::FlockDissection)
    }

    /// Whether fire has reached this flock.
    pub fn scatters(&self, grid: &TileGrid) -> bool {
        self.flies()
            && (self.conditions.iter().any(|c| c.status == Status::Burning)
                || burns(grid, self.pos))
    }
}

fn burns(grid: &TileGrid, p: GridPos) -> bool {
    matches!(
        grid.surface(p),
        Some(Surface::Fire { .. } | Surface::BurningOil { .. })
    )
}

/// Whether a fire on this level is near enough to `p` to keep the birds away from it.
pub fn near_fire(grid: &TileGrid, p: GridPos) -> bool {
    let span = |v: u16| v.saturating_sub(FIRE_FEAR)..=v.saturating_add(FIRE_FEAR);
    span(p.x).any(|x| span(p.y).any(|y| burns(grid, GridPos { x, y, ..p })))
}

/// How much of one flight's range it takes to get from `a` to `b`.
pub fn flight(a: GridPos, b: GridPos) -> u16 {
    distance(a, b) + SWOOP_LEVEL * u16::from(a.z.abs_diff(b.z))
}

impl Battle {
    pub(crate) fn field_murmuration(&mut self) {
        if let Some(id) = self.recast(UnitKind::Murmuration, FLOCK_BIRDS)
            && let Some((flock, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
        {
            // Some of the birds are always looking the other way.
            flock.facing = Facing::All;
        }
    }

    /// Whether the flock could fly to `to` with the AP for it. Walls, closed doors and floors on
    /// the way do not matter, only the tile it lands on.
    pub(crate) fn can_land(
        &self,
        grid: &TileGrid,
        flock: &Unit,
        to: GridPos,
    ) -> Result<(), BattleError> {
        if !flock.flies() {
            return Err(BattleError::Unavailable);
        }
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        if to == flock.pos || flight(flock.pos, to) > SWOOP_RANGE {
            return Err(BattleError::OutOfRange);
        }
        if self.occupied(to) {
            return Err(BattleError::Occupied);
        }
        if !crate::path::is_standable(grid, to) || near_fire(grid, to) || self.bars(flock, to) {
            return Err(BattleError::Blocked);
        }
        Ok(())
    }

    pub(super) fn swoop(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.can_land(grid, self.unit(id).ok_or(BattleError::UnknownUnit)?, to)?;
        let left = self
            .ap_of(id)
            .spend(u16::from(SWOOP_AP) * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, left);
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.pos = to;
        }
        self.advance_patrol(id, to);
        effects.events.push(Event::Swooped { unit: id, to });
        effects.events.push(Event::Moved { unit: id, to });
        Ok(())
    }

    /// Two agents behind a wall with no door on their side, a flock that has heard them, and a
    /// pool of oil beside a gas tank.
    fn garden() -> Self {
        let at = |x, y| GridPos { x, y, z: 0 };
        let agent = |id, y, initiative| {
            Unit::with_facing(
                UnitId(id),
                Side::Squad,
                at(3, y),
                10,
                initiative,
                Facing::East,
            )
            .with_weapon(crate::ranged::CARBINE)
        };
        let flock = |id, y, initiative| {
            Unit::with_facing(
                UnitId(id),
                Side::Enemy,
                at(11, y),
                FLOCK_BIRDS,
                initiative,
                Facing::All,
            )
            .with_kind(UnitKind::Murmuration)
        };
        let mut battle = Self::new(vec![
            agent(1, 5, 10),
            agent(2, 9, 9),
            flock(10, 4, 5),
            flock(11, 10, 4),
        ]);
        battle.deploy(crate::soldiers::Lineup::study());
        battle.pressure = Some(crate::pressure::Conditions::default());
        battle.hear(&[Act {
            at: at(4, 7),
            noise: Noise::Explosion,
            seen: Vec::new(),
        }]);
        battle
    }
}

/// Standalone deterministic scenario. The two agents never join a campaign.
pub fn murmuration_study() -> crate::replay::SimState {
    let mut garden = TileGridBuilder::new(16, 15, 1);
    for y in 0..15 {
        for x in 0..16 {
            let system = ((x, y) == (6, 7)).then_some(EmbeddedSystem::GasTank);
            let kind = match (x, y) {
                (0 | 15, _) | (_, 0 | 14) => PartKind::Wall,
                // The only way round on foot is at the far end.
                (8, 13) => PartKind::Floor,
                (8, _) => PartKind::Wall,
                _ if system.is_some() => PartKind::Prop,
                (5, 3 | 11) | (11, 7) => PartKind::Prop,
                _ => PartKind::Floor,
            };
            garden.place(
                GridPos { x, y, z: 0 },
                MapPart {
                    kind,
                    material: match kind {
                        PartKind::Prop if system.is_none() => Material::Wood,
                        PartKind::Prop => Material::Metal,
                        _ => Material::Concrete,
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
    crate::replay::SimState::mission(garden.build(), MURMURATION_SEED, Battle::garden(), 0)
}

#[cfg(test)]
#[path = "flock_tests.rs"]
mod tests;
