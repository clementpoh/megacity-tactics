//! A one-cell Amarant brute in the same test hall as the Bulwark.
use super::*;
use crate::{fog::Facing, ranged::CARBINE, replay::SimState};

pub const VATBORN_SEED: u64 = 2;
pub const VATBORN_HP: u16 = 8;
pub const VATBORN_VALUE: u32 = 25;

pub fn vatborn_study() -> SimState {
    let at = |x, y| GridPos { x, y, z: 0 };
    let mut battle = Battle::new(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(4, 5), 10, 10, Facing::East)
            .with_weapon(CARBINE),
        Unit::with_facing(UnitId(2), Side::Squad, at(4, 7), 10, 9, Facing::NorthEast)
            .with_weapon(CARBINE),
        Unit::with_facing(
            UnitId(10),
            Side::Enemy,
            at(7, 5),
            VATBORN_HP,
            5,
            Facing::West,
        )
        .with_kind(UnitKind::Vatborn),
    ]);
    battle.deploy(crate::soldiers::Lineup::study());
    SimState::mission(bulwark::graft_room(), VATBORN_SEED, battle, 0)
}

impl Unit {
    /// The advertised cell stays fixed even if its occupant moves away.
    pub fn haymaker_target(&self) -> Option<GridPos> {
        self.haymaker
    }
}

impl Battle {
    /// Keep the existing patrol's seat, route, position and initiative.
    pub(crate) fn field_vatborn(&mut self) {
        if let Some((unit, _)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.side == Side::Enemy && u.kind == UnitKind::Standard)
        {
            unit.kind = UnitKind::Vatborn;
            unit.hp = VATBORN_HP;
        }
    }

    pub fn impact_rules(&self) -> ImpactRules {
        self.impact_rules
    }

    pub(super) fn set_haymaker(&mut self, id: UnitId, cell: Option<GridPos>) {
        if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.haymaker = cell;
        }
    }

    /// Ending beside a visible opponent gives them their activation to dodge.
    pub(super) fn prepare_haymaker(&mut self, grid: &TileGrid, effects: &mut ActionEffects) {
        let Some(actor) = self.active().and_then(|id| self.unit(id)) else {
            return;
        };
        if self.impact_rules != ImpactRules::Current
            || actor.kind != UnitKind::Vatborn
            || actor.down.is_some()
        {
            return;
        }
        let (id, from) = (actor.id, actor.pos);
        if actor.haymaker.is_some() {
            // A vacated tile consumes the wind-up without choosing a replacement.
            self.resolve_dodge(id);
            self.set_haymaker(id, None);
            effects.events.push(Event::HaymakerMiss { unit: id });
            return;
        }
        if let Some(target) = crate::enemy_ai::adjacent_enemy(grid, self, id, actor.side)
            && let Some((_, at)) = self
                .unit(target)
                .and_then(|other| actor.contact(grid, other))
        {
            face_target(&mut self.units, id, from, at);
            self.mark_dodge(id, target, at, from);
            self.set_haymaker(id, Some(at));
        }
    }

    pub(super) fn punch_distance(&self, attacker: &Unit, victim: &Unit) -> u16 {
        match self.impact_rules {
            ImpactRules::Original => 0,
            ImpactRules::TwoTileFling => 2,
            ImpactRules::Current => victim.knockback_distance(if attacker.haymaker.is_some() {
                HAYMAKER_TILES
            } else {
                PUNCH_TILES
            }),
        }
    }
}
