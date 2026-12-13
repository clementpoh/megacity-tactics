//! Silt: small swarmers that live in flood water (ADR 0019, provisional; roster in
//! `docs/design/enemies.md`).
//!
//! - A Silt can only step into a flooded cell: water or electrified water. It may stand on
//!   dry ground (placed there, or the water went), but it cannot move from there except
//!   into water. Ordinary units are not affected.
//! - Electrified water kills a Silt outright, whenever it is in it after a command: by
//!   stepping in, by a cut conduit, or by the environment phase.
//! - One ordinary hit kills a Silt (`SILT_HP`).
//!
//! The numbers are named constants, to be tuned by playtesting.

use crate::battle::{ATTACK_DAMAGE, Side, Unit, UnitKind};
use crate::grid::{GridPos, Surface, TileGrid};
use crate::turn::UnitId;

/// A Silt's hit points: one ordinary attack kills it.
pub const SILT_HP: u16 = ATTACK_DAMAGE;

/// Whether `p` is flooded: water, live or not. A Silt can step only into such a cell.
pub fn is_water(grid: &TileGrid, p: GridPos) -> bool {
    matches!(
        grid.surface(p),
        Some(Surface::Water | Surface::ElectrifiedWater { .. })
    )
}

/// Whether `p` holds electrified water, which kills a Silt standing in it.
pub fn is_live(grid: &TileGrid, p: GridPos) -> bool {
    matches!(grid.surface(p), Some(Surface::ElectrifiedWater { .. }))
}

/// A Silt on the enemy side, at full hit points.
pub fn silt(id: UnitId, pos: GridPos, initiative: u8) -> Unit {
    Unit::new(id, Side::Enemy, pos, SILT_HP, initiative).with_kind(UnitKind::Silt)
}
