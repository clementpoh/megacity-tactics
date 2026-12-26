//! The Vatborn that House Amarant lends (ADR 0057). It goes for whatever the squad can see, and
//! otherwise keeps up with the squad.
use super::distance;
use crate::battle::{Battle, Side, Unit};
use crate::grid::{GridPos, TileGrid};
use crate::turn::UnitId;

/// How far behind an agent it stays.
const HEEL: u16 = 2;

/// Where it goes when it sees no enemy itself.
pub(super) fn goal(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<GridPos> {
    let me = battle.unit(id).filter(|_| battle.is_lent(id))?;
    let standing = |side| {
        battle
            .units()
            .filter(move |u| u.side() == side && u.down().is_none())
    };
    let nearest = |units: &mut dyn Iterator<Item = &Unit>| {
        units
            .map(|u| (distance(u.pos(), me.pos()), u.id(), u.pos()))
            .min()
    };
    let spotted = nearest(
        &mut standing(Side::Enemy).filter(|e| standing(Side::Squad).any(|a| a.sees_unit(grid, e))),
    );
    spotted
        .or_else(|| nearest(&mut standing(Side::Squad)).filter(|&(away, ..)| away > HEEL))
        .map(|(.., at)| at)
}
